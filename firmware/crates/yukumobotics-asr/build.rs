fn main() {
    yukumobotics_build::defaults::consumer(&["asr", "audio"]);
    yukumobotics_build::emit_env(&["VOICE_API_KEY"]);
    embuild::espidf::sysenv::output();
}
