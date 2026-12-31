fn main() {
    yukumobotics_build::defaults::consumer(&["agent", "asr", "capture", "speech"]);
    embuild::espidf::sysenv::output();
}
