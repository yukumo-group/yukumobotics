//! 共用 I²C。PCA9685、MPR121 和雷达 A 走同一条总线时用互斥串行访问。

use std::sync::{Arc, Mutex};

use esp_idf_svc::hal::i2c::I2cDriver;
use esp_idf_svc::sys::{ESP_FAIL, EspError, TickType_t};

pub trait I2cBus {
    fn write(&mut self, addr: u8, bytes: &[u8], timeout: TickType_t) -> Result<(), EspError>;
    fn write_read(
        &mut self,
        addr: u8,
        bytes: &[u8],
        buffer: &mut [u8],
        timeout: TickType_t,
    ) -> Result<(), EspError>;
}

impl I2cBus for I2cDriver<'_> {
    fn write(&mut self, addr: u8, bytes: &[u8], timeout: TickType_t) -> Result<(), EspError> {
        I2cDriver::write(self, addr, bytes, timeout)
    }

    fn write_read(
        &mut self,
        addr: u8,
        bytes: &[u8],
        buffer: &mut [u8],
        timeout: TickType_t,
    ) -> Result<(), EspError> {
        I2cDriver::write_read(self, addr, bytes, buffer, timeout)
    }
}

#[derive(Clone)]
pub struct SharedI2c {
    inner: Arc<Mutex<I2cDriver<'static>>>,
}

impl SharedI2c {
    pub fn new(i2c: I2cDriver<'static>) -> Self {
        Self {
            inner: Arc::new(Mutex::new(i2c)),
        }
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, I2cDriver<'static>>, EspError> {
        self.inner
            .lock()
            .map_err(|_| EspError::from_infallible::<ESP_FAIL>())
    }
}

impl I2cBus for SharedI2c {
    fn write(&mut self, addr: u8, bytes: &[u8], timeout: TickType_t) -> Result<(), EspError> {
        self.lock()?.write(addr, bytes, timeout)
    }

    fn write_read(
        &mut self,
        addr: u8,
        bytes: &[u8],
        buffer: &mut [u8],
        timeout: TickType_t,
    ) -> Result<(), EspError> {
        self.lock()?.write_read(addr, bytes, buffer, timeout)
    }
}
