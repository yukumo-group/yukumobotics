#!/usr/bin/env python3
"""Build HiwonderCart locally, copy the image to a Raspberry Pi, and flash the Uno over USB."""
from __future__ import annotations

import argparse
import getpass
import os
import shutil
import stat
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CART_DIR = ROOT / "firmware" / "cart" / "HiwonderCart"
HEX_PATH = CART_DIR / ".pio" / "build" / "uno" / "firmware.hex"
GUI_SRC = Path(__file__).resolve().parent / "hiwonder_cart_gui.py"
LOCAL_CFG = Path(__file__).resolve().parent / "hiwonder_pi.local"
REMOTE_DIR = ".local/share/hiwonder-cart"
REMOTE_HEX = "/tmp/hiwondercart-firmware.hex"


def load_local_cfg() -> dict[str, str]:
    values: dict[str, str] = {}
    if not LOCAL_CFG.is_file():
        return values
    for raw in LOCAL_CFG.read_text(encoding="utf-8").splitlines():
        line = raw.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        key, value = line.split("=", 1)
        values[key.strip()] = value.strip().strip("'").strip('"')
    return values


CFG = load_local_cfg()


def cfg_get(name: str, default: str = "") -> str:
    return os.environ.get(name) or CFG.get(name, default)


class PiSession:
    def __init__(self, host: str, user: str, password: str | None) -> None:
        self.host = host
        self.user = user
        self.password = password
        self.target = f"{user}@{host}"
        self._askpass: Path | None = None
        self._control_dir = Path(tempfile.mkdtemp(prefix="hiwonder-ssh-"))
        self._control_path = str(self._control_dir / "ctl")

    def close(self) -> None:
        subprocess.run(
            [
                "ssh",
                "-o",
                f"ControlPath={self._control_path}",
                "-O",
                "exit",
                self.target,
            ],
            text=True,
            capture_output=True,
        )
        if self._askpass is not None:
            try:
                self._askpass.unlink()
            except OSError:
                pass
            self._askpass = None
        try:
            self._control_dir.rmdir()
        except OSError:
            pass

    def _env(self) -> dict[str, str]:
        env = os.environ.copy()
        if not self.password:
            return env
        if self._askpass is None:
            handle = tempfile.NamedTemporaryFile("w", prefix="hiwonder-askpass-", delete=False)
            handle.write("#!/bin/sh\nprintf '%s\\n' \"$PI_SSH_PASSWORD\"\n")
            handle.close()
            path = Path(handle.name)
            path.chmod(path.stat().st_mode | stat.S_IEXEC)
            self._askpass = path
        env["PI_SSH_PASSWORD"] = self.password
        env["SSH_ASKPASS"] = str(self._askpass)
        env["SSH_ASKPASS_REQUIRE"] = "force"
        env.setdefault("DISPLAY", ":0")
        return env

    def _ssh_opts(self, batch: bool) -> list[str]:
        opts = [
            "-o",
            "StrictHostKeyChecking=accept-new",
            "-o",
            "ConnectTimeout=10",
            "-o",
            "ControlMaster=auto",
            "-o",
            f"ControlPath={self._control_path}",
            "-o",
            "ControlPersist=60",
        ]
        if batch:
            opts.extend(["-o", "BatchMode=yes"])
        elif self.password:
            opts.extend(
                [
                    "-o",
                    "PreferredAuthentications=password",
                    "-o",
                    "PubkeyAuthentication=no",
                    "-o",
                    "NumberOfPasswordPrompts=1",
                ]
            )
        return opts

    def run(self, remote: str, timeout: int = 60) -> subprocess.CompletedProcess[str]:
        if not self.password:
            keyed = subprocess.run(
                ["ssh", *self._ssh_opts(batch=True), self.target, remote],
                text=True,
                capture_output=True,
                timeout=timeout,
            )
            if keyed.returncode != 0:
                sys.stderr.write(keyed.stderr)
            return keyed
        return subprocess.run(
            ["ssh", *self._ssh_opts(batch=False), self.target, remote],
            text=True,
            capture_output=True,
            timeout=timeout,
            env=self._env(),
            stdin=subprocess.DEVNULL,
        )

    def copy(self, local: Path, remote: str, timeout: int = 60) -> None:
        dest = f"{self.target}:{remote}"
        if not self.password:
            copied = subprocess.run(
                ["scp", *self._ssh_opts(batch=True), str(local), dest],
                text=True,
                capture_output=True,
                timeout=timeout,
            )
        else:
            copied = subprocess.run(
                ["scp", *self._ssh_opts(batch=False), str(local), dest],
                text=True,
                capture_output=True,
                timeout=timeout,
                env=self._env(),
                stdin=subprocess.DEVNULL,
            )
        if copied.returncode != 0:
            sys.stderr.write(copied.stderr)
            raise SystemExit(f"scp 失败: {local} -> {dest}")


def find_pio() -> str:
    found = shutil.which("pio")
    if found:
        return found
    fallback = Path.home() / ".platformio" / "penv" / "bin" / "pio"
    if fallback.is_file():
        return str(fallback)
    raise SystemExit("未找到 pio。先安装 PlatformIO，或把 pio 加入 PATH。")


def build_firmware() -> Path:
    pio = find_pio()
    print(f"编译 {CART_DIR} …")
    built = subprocess.run([pio, "run", "-e", "uno"], cwd=CART_DIR)
    if built.returncode != 0:
        raise SystemExit("PlatformIO 编译失败")
    if not HEX_PATH.is_file():
        raise SystemExit(f"未生成 {HEX_PATH}")
    return HEX_PATH


def require_ok(result: subprocess.CompletedProcess[str], action: str) -> str:
    if result.returncode != 0:
        sys.stderr.write(result.stdout)
        sys.stderr.write(result.stderr)
        raise SystemExit(f"{action} 失败")
    return result.stdout


def remote_home(session: PiSession) -> str:
    out = require_ok(session.run("printf %s \"$HOME\""), "读取远程 HOME")
    home = out.strip()
    if not home:
        raise SystemExit("远程 HOME 为空")
    return home


def flash(session: PiSession, hex_path: Path, verify: bool) -> None:
    print("检查树莓派上的 avrdude 与 Uno …")
    probe = session.run(
        "set -e; "
        "command -v avrdude >/dev/null; "
        "PORT=$(ls /dev/serial/by-id/usb-Arduino* 2>/dev/null | head -n 1); "
        "if [ -z \"$PORT\" ]; then PORT=/dev/ttyACM0; fi; "
        "test -e \"$PORT\"; "
        "printf '%s\\n' \"$PORT\""
    )
    port = require_ok(probe, "查找 Uno 串口").strip().splitlines()[-1]
    print(f"串口 {port}")
    print("若蓝牙模块仍插在 Uno 的 TX/RX 上，请先拔掉，否则烧录会失败。")
    session.run("pkill -f '[h]iwonder_cart_gui.py' || true")
    session.copy(hex_path, REMOTE_HEX)
    flash_cmd = (
        "set -e; "
        f"PORT='{port}'; "
        "avrdude -p atmega328p -c arduino -P \"$PORT\" -b 115200 -n; "
        f"avrdude -p atmega328p -c arduino -P \"$PORT\" -b 115200 -D -U flash:w:{REMOTE_HEX}:i"
    )
    flashed = session.run(flash_cmd, timeout=90)
    sys.stdout.write(flashed.stdout)
    sys.stderr.write(flashed.stderr)
    if flashed.returncode != 0:
        raise SystemExit("avrdude 烧录失败。确认已拔掉占用串口的蓝牙模块，且当前用户在 dialout 组。")
    print("烧录完成")
    if verify:
        ping(session)


def ping(session: PiSession) -> None:
    script = r"""
python3 - <<'PY'
import glob, time, serial
ports = sorted(glob.glob("/dev/serial/by-id/usb-Arduino*"))
port = ports[0] if ports else "/dev/ttyACM0"
ser = serial.Serial(port, 9600, timeout=0.3)
time.sleep(2.2)
boot = ser.read(ser.in_waiting or 1)
time.sleep(0.4)
boot += ser.read(ser.in_waiting or 0)
print(boot.decode("utf-8", "replace").strip())
ser.reset_input_buffer()
ser.write(b"PING\n")
ser.flush()
time.sleep(0.4)
print(ser.read(ser.in_waiting or 64).decode("utf-8", "replace").strip())
ser.write(b"STOP\n")
ser.flush()
time.sleep(0.2)
print(ser.read(ser.in_waiting or 64).decode("utf-8", "replace").strip())
ser.close()
PY
"""
    result = session.run(script, timeout=20)
    sys.stdout.write(result.stdout)
    sys.stderr.write(result.stderr)
    if result.returncode != 0 or "pong" not in result.stdout.lower():
        raise SystemExit("串口握手失败")
    print("握手成功")


def deploy_gui(session: PiSession, launch: bool) -> None:
    home = remote_home(session)
    remote_dir = f"{home}/{REMOTE_DIR}"
    remote_gui = f"{remote_dir}/hiwonder_cart_gui.py"
    desktop_dir = f"{home}/Desktop"
    desktop_path = f"{desktop_dir}/hiwonder-cart.desktop"
    require_ok(session.run(f"mkdir -p '{remote_dir}' '{desktop_dir}'"), "创建远程目录")
    session.copy(GUI_SRC, remote_gui)
    desktop = "\n".join(
        [
            "[Desktop Entry]",
            "Type=Application",
            "Name=履带车",
            "Comment=方向键控制履带车",
            f"Exec=python3 {remote_gui}",
            "Terminal=false",
            "Categories=Utility;",
            "",
        ]
    )
    with tempfile.NamedTemporaryFile("w", encoding="utf-8", suffix=".desktop", delete=False) as handle:
        handle.write(desktop)
        local_desktop = Path(handle.name)
    try:
        session.copy(local_desktop, desktop_path)
    finally:
        local_desktop.unlink(missing_ok=True)
    require_ok(
        session.run(
            f"chmod 755 '{remote_gui}'; chmod 644 '{desktop_path}'; "
            f"gio set '{desktop_path}' metadata::trusted true >/dev/null 2>&1 || true"
        ),
        "安装桌面入口",
    )
    print(f"桌面入口 {desktop_path}")
    if launch:
        launch_gui(session, remote_gui)


def launch_gui(session: PiSession, remote_gui: str) -> None:
    session.run("pkill -f '[h]iwonder_cart_gui.py' || true")
    cmd = (
        "export XDG_RUNTIME_DIR=/run/user/$(id -u); "
        "export WAYLAND_DISPLAY=${WAYLAND_DISPLAY:-wayland-0}; "
        "export DISPLAY=${DISPLAY:-:0}; "
        f"nohup python3 '{remote_gui}' >/tmp/hiwonder-cart-gui.log 2>&1 & "
        "echo $!"
    )
    out = require_ok(session.run(cmd), "启动界面")
    print(f"已在桌面启动界面 pid {out.strip()}")


def add_common(parser: argparse.ArgumentParser) -> None:
    parser.add_argument("--host", default=cfg_get("PI_HOST"), help="树莓派地址，或环境变量 PI_HOST")
    parser.add_argument("--user", default=cfg_get("PI_USER", "dnv"), help="SSH 用户，默认 dnv")
    parser.add_argument(
        "--password",
        default=cfg_get("PI_SSH_PASSWORD") or cfg_get("SSHPASS"),
        help="SSH 密码。优先用密钥；也可设 PI_SSH_PASSWORD",
    )


def make_session(args: argparse.Namespace) -> PiSession:
    if not args.host:
        raise SystemExit("请设置 --host 或 PI_HOST，也可写入 tools/hiwonder_pi.local")
    password = args.password or None
    session = PiSession(args.host, args.user, password)
    probe = session.run("printf PI_OK", timeout=15)
    if probe.returncode == 0 and "PI_OK" in probe.stdout:
        return session
    if password:
        sys.stderr.write(probe.stderr)
        session.close()
        raise SystemExit("SSH 登录失败")
    password = getpass.getpass(f"{args.user}@{args.host} 密码: ")
    session.close()
    session = PiSession(args.host, args.user, password)
    probe = session.run("printf PI_OK", timeout=15)
    if probe.returncode != 0 or "PI_OK" not in probe.stdout:
        sys.stderr.write(probe.stderr)
        session.close()
        raise SystemExit("SSH 登录失败")
    return session


def main() -> None:
    parser = argparse.ArgumentParser(description="通过树莓派 USB 烧录并部署 Hiwonder 履带车工具")
    sub = parser.add_subparsers(dest="cmd", required=True)

    flash_p = sub.add_parser("flash", help="本机编译，拷到树莓派，经 USB 烧录 Uno")
    add_common(flash_p)
    flash_p.add_argument("--skip-build", action="store_true", help="使用已有 firmware.hex")
    flash_p.add_argument("--no-verify", action="store_true", help="烧录后不做 PING")
    flash_p.add_argument("--gui", action="store_true", help="烧录后部署并打开桌面控制界面")

    gui_p = sub.add_parser("deploy-gui", help="把方向键控制界面装到树莓派桌面")
    add_common(gui_p)
    gui_p.add_argument("--launch", action="store_true", help="安装后立即在桌面打开")

    ping_p = sub.add_parser("ping", help="经树莓派串口发送 PING / STOP，不驱动行驶")
    add_common(ping_p)

    args = parser.parse_args()
    session = make_session(args)
    try:
        if args.cmd == "flash":
            hex_path = HEX_PATH if args.skip_build else build_firmware()
            if args.skip_build and not hex_path.is_file():
                raise SystemExit(f"未找到 {hex_path}")
            flash(session, hex_path, verify=not args.no_verify)
            if args.gui:
                deploy_gui(session, launch=True)
        elif args.cmd == "deploy-gui":
            deploy_gui(session, launch=args.launch)
        elif args.cmd == "ping":
            ping(session)
    finally:
        session.close()


if __name__ == "__main__":
    main()
