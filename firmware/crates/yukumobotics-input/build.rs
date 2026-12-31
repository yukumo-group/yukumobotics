fn main() {
    yukumobotics_build::defaults::consumer(&[
        "board.mpr121",
        "board.mpu6050",
        "board.ld017",
        "audio",
        "utterance",
        "wake",
        "capture",
    ]);
    embuild::espidf::sysenv::output();
}
