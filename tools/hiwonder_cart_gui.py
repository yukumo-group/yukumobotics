#!/usr/bin/env python3
"""Raspberry Pi desktop controller for the Hiwonder tracked cart.

Uses the same newline-terminated serial protocol as the ESP32 cart page.
"""
from __future__ import annotations

import glob
import os
import sys
import time
import tkinter as tk
from tkinter import ttk

try:
    import serial
    from serial.tools import list_ports
except ImportError:
    sys.exit("需要 python3-serial")

BAUD = 9600
HOLD_MS = 150
DEFAULT_SPEED = 40
KEY_RELEASE_GRACE_MS = 45
CONNECT_RETRY_MS = 2000
BUTTON_FONT = ("Sans", 22, "bold")

DIR_KEYS = {
    "Up": "up",
    "Down": "down",
    "Left": "left",
    "Right": "right",
    "w": "up",
    "s": "down",
    "a": "left",
    "d": "right",
    "W": "up",
    "S": "down",
    "A": "left",
    "D": "right",
}


def find_uno_port() -> str | None:
    by_id = sorted(glob.glob("/dev/serial/by-id/usb-Arduino*"))
    if by_id:
        return by_id[0]
    for info in list_ports.comports():
        text = " ".join(
            part for part in (info.device, info.description, info.hwid, info.manufacturer) if part
        ).lower()
        if "arduino" in text or "2341:0043" in text:
            return info.device
    for path in ("/dev/ttyACM0", "/dev/ttyUSB0"):
        if os.path.exists(path):
            return path
    return None


def motion_command(order: list[str], speed: int) -> str:
    if not order:
        return "STOP"
    held = set(order)
    latest = order[-1]
    opposite = {"up": "down", "down": "up", "left": "right", "right": "left"}
    held.discard(opposite[latest])
    up = "up" in held
    down = "down" in held
    left = "left" in held
    right = "right" in held
    if not (up or down or left or right):
        return "STOP"
    half = max(10, speed // 2)
    if up and left:
        return f"MOTOR {half} {speed}"
    if up and right:
        return f"MOTOR {speed} {half}"
    if down and left:
        return f"MOTOR {-half} {-speed}"
    if down and right:
        return f"MOTOR {-speed} {-half}"
    if up:
        return "F"
    if down:
        return "B"
    if left:
        return "L"
    return "R"


class CartLink:
    def __init__(self) -> None:
        self.ser: serial.Serial | None = None
        self.port = ""

    @property
    def connected(self) -> bool:
        return self.ser is not None and self.ser.is_open

    def connect(self) -> str:
        self.close(send_stop=False)
        port = find_uno_port()
        if not port:
            raise RuntimeError("未找到 Arduino Uno 串口")
        ser = serial.Serial(port, BAUD, timeout=0.2)
        time.sleep(2.2)
        ser.reset_input_buffer()
        self.ser = ser
        self.port = port
        reply = self.send("PING")
        if "pong" not in reply.lower():
            raise RuntimeError(f"握手失败: {reply or '无回复'}")
        return reply

    def send(self, line: str) -> str:
        if not self.connected or self.ser is None:
            raise RuntimeError("串口未连接")
        payload = (line.strip() + "\n").encode("ascii")
        self.ser.write(payload)
        self.ser.flush()
        deadline = time.time() + 0.4
        chunks: list[bytes] = []
        while time.time() < deadline:
            waiting = self.ser.in_waiting
            if waiting:
                chunks.append(self.ser.read(waiting))
                if b"\n" in b"".join(chunks):
                    break
            else:
                time.sleep(0.02)
        return b"".join(chunks).decode("utf-8", "replace").strip()

    def write(self, line: str) -> None:
        if not self.connected or self.ser is None:
            raise RuntimeError("串口未连接")
        payload = (line.strip() + "\n").encode("ascii")
        self.ser.write(payload)
        self.ser.flush()
        waiting = self.ser.in_waiting
        if waiting:
            self.ser.read(waiting)

    def close(self, send_stop: bool = True) -> None:
        if self.ser is None:
            return
        try:
            if send_stop and self.ser.is_open:
                self.ser.write(b"HALT\n")
                self.ser.flush()
                time.sleep(0.05)
        except serial.SerialException:
            pass
        try:
            self.ser.close()
        except serial.SerialException:
            pass
        self.ser = None
        self.port = ""


class CartGui:
    def __init__(self, root: tk.Tk) -> None:
        self.root = root
        self.link = CartLink()
        self.held: set[str] = set()
        self.held_order: list[str] = []
        self.pending_release: dict[str, str] = {}
        self.hold_job: str | None = None
        self.retry_job: str | None = None
        self.last_cmd = ""
        self.speed = tk.IntVar(value=DEFAULT_SPEED)
        self.speed_text = tk.StringVar(value=str(DEFAULT_SPEED))
        self.status = tk.StringVar(value="")
        self.speed_ready = False

        root.title("履带车")
        root.geometry("780x430")
        root.minsize(640, 400)
        root.protocol("WM_DELETE_WINDOW", self.on_close)
        root.bind("<KeyPress>", self.on_key_press)
        root.bind("<KeyRelease>", self.on_key_release)
        root.bind("<FocusOut>", self.on_focus_out)
        root.bind("<space>", lambda _e: self.stop_motion())
        root.bind("<Escape>", lambda _e: self.stop_motion())

        bottom = ttk.Frame(root)
        bottom.pack(side="bottom", fill="x", padx=12, pady=10)
        ttk.Label(bottom, textvariable=self.speed_text, width=4, font=("Sans", 16)).pack(side="right")
        self.scale = ttk.Scale(
            bottom,
            from_=10,
            to=100,
            orient="horizontal",
            variable=self.speed,
        )
        self.scale.pack(side="left", fill="x", expand=True, padx=(0, 8))
        self.speed.set(DEFAULT_SPEED)
        self.scale.set(DEFAULT_SPEED)
        ttk.Label(root, textvariable=self.status, anchor="center").pack(side="bottom", fill="x")
        self.root.after_idle(self.arm_speed_control)

        grid = ttk.Frame(root)
        grid.pack(fill="both", expand=True, padx=16, pady=12)
        self._hold_button(grid, "前进", "up", 0, 1)
        self._hold_button(grid, "左转", "left", 1, 0)
        stop = tk.Button(grid, text="全停", font=BUTTON_FONT, command=self.stop_motion)
        stop.grid(row=1, column=1, sticky="nsew", padx=8, pady=8)
        self._hold_button(grid, "右转", "right", 1, 2)
        self._hold_button(grid, "后退", "down", 2, 1)
        for i in range(3):
            grid.columnconfigure(i, weight=1, uniform="pad")
            grid.rowconfigure(i, weight=1, uniform="pad")

        self.root.after(200, self.connect)

    def reset_default_speed(self) -> None:
        self.speed.set(DEFAULT_SPEED)
        self.scale.set(DEFAULT_SPEED)
        self.speed_text.set(str(DEFAULT_SPEED))

    def arm_speed_control(self) -> None:
        self.reset_default_speed()
        self.scale.configure(command=self.on_speed)
        self.speed_ready = True

    def _hold_button(self, parent: ttk.Frame, text: str, direction: str, row: int, col: int) -> None:
        btn = tk.Button(parent, text=text, font=BUTTON_FONT)
        btn.grid(row=row, column=col, sticky="nsew", padx=8, pady=8)
        btn.bind("<ButtonPress-1>", lambda _e, d=direction: self.press_dir(d))
        btn.bind("<ButtonRelease-1>", lambda _e, d=direction: self.release_dir(d))

    def connect(self) -> None:
        if self.retry_job:
            self.root.after_cancel(self.retry_job)
            self.retry_job = None
        try:
            self.link.connect()
            if not self.speed_ready:
                self.arm_speed_control()
            self.send_line(f"SPEED {int(self.speed.get())}")
            self.status.set("")
        except Exception as exc:
            self.link.close(send_stop=False)
            self.status.set(str(exc))
            self.retry_job = self.root.after(CONNECT_RETRY_MS, self.connect)

    def send_line(self, line: str) -> None:
        if not self.link.connected:
            return
        try:
            self.link.write(line)
            if self.status.get():
                self.status.set("")
        except Exception as exc:
            self.status.set(str(exc))
            self.link.close(send_stop=False)
            if self.retry_job is None:
                self.retry_job = self.root.after(CONNECT_RETRY_MS, self.connect)

    def on_speed(self, value: str) -> None:
        if not self.speed_ready:
            return
        speed = int(round(float(value)))
        speed = max(10, min(100, speed))
        self.speed.set(speed)
        self.speed_text.set(str(speed))
        if self.link.connected:
            self.send_line(f"SPEED {speed}")

    def press_dir(self, direction: str) -> None:
        job = self.pending_release.pop(direction, None)
        if job:
            self.root.after_cancel(job)
        self.held.add(direction)
        if direction in self.held_order:
            self.held_order.remove(direction)
        self.held_order.append(direction)
        self.refresh_motion()
        self.ensure_hold_loop()

    def release_dir(self, direction: str) -> None:
        def finish() -> None:
            self.pending_release.pop(direction, None)
            self.held.discard(direction)
            if direction in self.held_order:
                self.held_order.remove(direction)
            self.refresh_motion()

        old = self.pending_release.pop(direction, None)
        if old:
            self.root.after_cancel(old)
        self.pending_release[direction] = self.root.after(KEY_RELEASE_GRACE_MS, finish)

    def on_key_press(self, event: tk.Event) -> None:
        direction = DIR_KEYS.get(event.keysym)
        if direction:
            self.press_dir(direction)

    def on_key_release(self, event: tk.Event) -> None:
        direction = DIR_KEYS.get(event.keysym)
        if direction:
            self.release_dir(direction)

    def on_focus_out(self, _event: tk.Event) -> None:
        if self.root.focus_get() is None:
            self.stop_motion()

    def ensure_hold_loop(self) -> None:
        if self.hold_job is None:
            self.hold_job = self.root.after(HOLD_MS, self.hold_tick)

    def hold_tick(self) -> None:
        self.hold_job = None
        if self.held:
            self.refresh_motion()
            self.ensure_hold_loop()

    def refresh_motion(self) -> None:
        cmd = motion_command(self.held_order, int(self.speed.get()))
        if cmd == "STOP":
            if self.last_cmd and self.last_cmd not in ("STOP", "HALT"):
                self.send_line("STOP")
            self.last_cmd = "STOP"
            return
        self.send_line(cmd)
        self.last_cmd = cmd

    def stop_motion(self) -> None:
        for job in self.pending_release.values():
            self.root.after_cancel(job)
        self.pending_release.clear()
        self.held.clear()
        self.held_order.clear()
        if self.hold_job:
            self.root.after_cancel(self.hold_job)
            self.hold_job = None
        if self.link.connected:
            self.send_line("HALT")
        self.last_cmd = "HALT"

    def on_close(self) -> None:
        if self.retry_job:
            self.root.after_cancel(self.retry_job)
            self.retry_job = None
        self.stop_motion()
        self.link.close(send_stop=True)
        self.root.destroy()


def main() -> None:
    root = tk.Tk()
    CartGui(root)
    root.mainloop()


if __name__ == "__main__":
    main()
