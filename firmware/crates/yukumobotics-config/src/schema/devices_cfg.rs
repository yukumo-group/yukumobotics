//! 外围硬件开关。出厂全部启用，网页改完下次重启生效。

use serde::{Deserialize, Serialize};

use crate::devices as compiled;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DevicesRuntime {
    #[serde(default = "default_true")]
    pub ws2812: bool,
    #[serde(default = "default_true")]
    pub boot: bool,
    #[serde(default = "default_true")]
    pub inmp441: bool,
    #[serde(default = "default_true")]
    pub max98357a: bool,
    #[serde(default = "default_true")]
    pub pca9685: bool,
    #[serde(default = "default_true")]
    pub mpr121: bool,
    #[serde(default = "default_true")]
    pub mpu6050: bool,
    #[serde(default = "default_true")]
    pub ld017: bool,
}

impl DevicesRuntime {
    pub fn i2c_needed(&self) -> bool {
        self.pca9685 || self.mpr121 || self.mpu6050 || self.ld017
    }
}

pub fn defaults() -> DevicesRuntime {
    DevicesRuntime {
        ws2812: compiled::WS2812,
        boot: compiled::BOOT,
        inmp441: compiled::INMP441,
        max98357a: compiled::MAX98357A,
        pca9685: compiled::PCA9685,
        mpr121: compiled::MPR121,
        mpu6050: compiled::MPU6050,
        ld017: compiled::LD017,
    }
}

fn default_true() -> bool {
    true
}
