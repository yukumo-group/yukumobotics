# AGENTS.md

所有固件路径相对于 `firmware/`，在该目录运行 Cargo。其他子项目独立维护。

## Project-specific notes

- Target chip: `esp32s3` (`xtensa-esp32s3-espidf`); keep dependencies, HAL features, and examples compatible with this chip.
- This is a `std` Rust project built on top of ESP-IDF (`esp-idf-svc` / `esp-idf-hal` / `esp-idf-sys`).
- `.cargo/config.toml` configures the target (`xtensa-esp32s3-espidf`), `ldproxy` linker, `espflash` runner, `build-std`, and `ESP_IDF_VERSION`.
- `sdkconfig.defaults` holds ESP-IDF Kconfig defaults (240 MHz CPU, 1000 Hz FreeRTOS tick, 16 MB Flash, Octal SPI PSRAM, main/pthread stack sizes).
- Logging uses the standard `log` crate (`info!`, `warn!`, `error!`), initialized via `esp_idf_svc::log::EspLogger::initialize_default()`.
- `cargo run --release --bin <name>` uses `espflash flash --monitor` as configured in `.cargo/config.toml`.
- Build prerequisites: `esp` rustup toolchain (`espup` + `source ~/export-esp.sh`), `ldproxy`, `cmake`, `ninja`, and `espflash` for flashing/monitoring.

## Useful references

- esp-idf-svc docs: https://docs.rs/esp-idf-svc/latest/esp_idf_svc/
- esp-idf-hal docs: https://docs.rs/esp-idf-hal/latest/esp_idf_hal/
- esp-idf-sys docs: https://docs.rs/esp-idf-sys/latest/esp_idf_sys/
- ESP-IDF docs (ESP32-S3): https://docs.espressif.com/projects/esp-idf/en/stable/esp32s3/index.html
