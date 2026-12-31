fn main() {
    yukumobotics_build::defaults::consumer(&["audio", "speech"]);
    yukumobotics_build::emit_env(&["AQTK10_DEV_KEY", "VOICE_API_KEY"]);
    embuild::espidf::sysenv::output();
}
