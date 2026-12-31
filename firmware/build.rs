use std::fs;
use std::time::SystemTime;

#[path = "build/hardware_codegen.rs"]
mod hardware_codegen;

fn main() {
    let root = std::path::Path::new(".");
    let dest = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let source = root.join("config.toml");
    yukumobotics_build::defaults::generate_application(&source, &dest.join("config_gen.rs"));
    hardware_codegen::generate(root, &dest);
    let component_files = [
        "components/micro_wake_word/CMakeLists.txt",
        "components/micro_wake_word/mww.cpp",
        "components/micro_wake_word/include/mww.h",
        "components/aquestalk10/CMakeLists.txt",
        "components/aquestalk10/shim.h",
        "components/aquestalk10/include/aqtk10.h",
        "components/aquestalk10/gen_image_esp.py",
    ];
    for path in component_files {
        println!("cargo:rerun-if-changed={path}");
    }
    println!("cargo:rerun-if-changed=sdkconfig.defaults");
    println!("cargo:rustc-check-cfg=cfg(esp_idf_bt_nimble_enabled)");

    // esp-idf-sys 0.39 只跟踪 sdkconfig.defaults。本地 C/C++ 组件更新后，
    // 先抬高该文件时间戳，下一次 cargo 才会重编 ESP-IDF 组件。
    if component_newer_than_sdkconfig(&component_files) {
        let now = filetime_now();
        let _ = fs::File::open("sdkconfig.defaults").and_then(|file| file.set_modified(now));
    }

    yukumobotics_build::emit_env(&[
        "VOICE_API_KEY",
        "DEEPSEEK_API_KEY",
        "WIFI_SSID",
        "WIFI_PASS",
        "AQTK10_DEV_KEY",
    ]);
    embuild::espidf::sysenv::output();
    let cart = emit_nimble_gatt_client_cfg();
    build_web(&dest, cart);
}

fn build_web(dest: &std::path::Path, cart: bool) {
    for path in [
        "src",
        "index.html",
        "vite.config.ts",
        "tsconfig.json",
        "test",
        "package.json",
        "pnpm-lock.yaml",
    ] {
        println!("cargo:rerun-if-changed=../apps/web/{path}");
    }
    let status = std::process::Command::new("pnpm")
        .current_dir("../apps/web")
        .env("YUKUMO_CART", if cart { "1" } else { "0" })
        .args(["run", "build", "--outDir"])
        .arg(dest.join("web"))
        .arg("--emptyOutDir")
        .status()
        .expect("构建网页需要 Node.js 和 pnpm");
    assert!(
        status.success(),
        "网页构建失败，请先在 apps/web 运行 pnpm install --frozen-lockfile"
    );
}

/// ESP-IDF 5.3 的 NimBLE 在打开 Central 后就会编译 GATT client，但不再导出
/// `CONFIG_BT_NIMBLE_GATT_CLIENT`。`esp-idf-svc` 0.54 仍用这个 cfg 打开客户端 API。
fn emit_nimble_gatt_client_cfg() -> bool {
    let defaults = fs::read_to_string("sdkconfig.defaults").unwrap_or_default();
    let enabled = defaults
        .lines()
        .any(|line| line.trim() == "CONFIG_BT_NIMBLE_ENABLED=y");
    if enabled {
        println!("cargo:rustc-cfg=esp_idf_bt_nimble_gatt_client");
        println!("cargo:rustc-check-cfg=cfg(esp_idf_bt_nimble_gatt_client)");
    }
    enabled
}

fn component_newer_than_sdkconfig(component_files: &[&str]) -> bool {
    let Ok(sdk_mtime) = fs::metadata("sdkconfig.defaults").and_then(|meta| meta.modified()) else {
        return false;
    };
    component_files.iter().any(|path| {
        fs::metadata(path)
            .and_then(|meta| meta.modified())
            .map(|mtime| mtime > sdk_mtime)
            .unwrap_or(false)
    })
}

fn filetime_now() -> SystemTime {
    SystemTime::now()
}
