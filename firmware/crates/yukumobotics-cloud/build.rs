fn main() {
    yukumobotics_build::emit_env(&[
        "VOICE_API_KEY",
        "DEEPSEEK_API_KEY",
        "WIFI_SSID",
        "WIFI_PASS",
        "AQTK10_DEV_KEY",
    ]);
    embuild::espidf::sysenv::output();
}
