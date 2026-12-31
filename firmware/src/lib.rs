pub mod board;
#[cfg(esp_idf_bt_nimble_enabled)]
pub mod cart;
pub mod config;

/// Common startup for firmware binaries, before any peripheral probes.
pub fn startup() {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();
    board::interlock::init_output_interlock().expect("board output interlock");
    config::runtime::bind_views();
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        let _ = board::interlock::disable_outputs();
        previous(panic);
    }));
}

// Cargo.toml disables libtest for the ESP-IDF target.
#[cfg(all(test, target_os = "espidf"))]
fn main() {
    startup();
    yukumobotics_board::safety::tests::run();
    println!("Rev.A safety checks passed");
}
