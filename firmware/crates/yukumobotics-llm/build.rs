fn main() {
    yukumobotics_build::defaults::consumer(&["deepseek"]);
    yukumobotics_build::emit_env(&["DEEPSEEK_API_KEY"]);
    embuild::espidf::sysenv::output();
}
