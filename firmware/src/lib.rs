pub mod board;
#[cfg(esp_idf_bt_nimble_enabled)]
pub mod cart;
pub mod config;

// Cargo.toml disables libtest for the ESP-IDF target.
#[cfg(all(test, target_os = "espidf"))]
fn main() {
    esp_idf_svc::sys::link_patches();
    yukumobotics_board::gpio_map::safe_start().expect("Rev.A output interlock");
    yukumobotics_board::safety::tests::run();
    println!("Rev.A safety checks passed");
}
