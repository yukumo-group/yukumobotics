fn main() {
    yukumobotics_build::defaults::consumer(&["audio", "speech", "board.sg90", "board.pca9685"]);
    embuild::espidf::sysenv::output();
}
