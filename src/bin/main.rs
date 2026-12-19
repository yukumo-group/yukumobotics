#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use defmt::info;
use embassy_executor::Spawner;
use esp_hal::clock::CpuClock;
use esp_hal::i2c::master::{Config as I2cConfig, I2c};
use esp_hal::rmt::{Rmt, RmtConfig};
use esp_hal::time::Rate;
use esp_hal::timer::timg::TimerGroup;
use panic_rtt_target as _;
use yukumobotics::mpr121::{Mpr121, Mpr121Config};
use yukumobotics::ws2812::{Hsv, Ws2812};

extern crate alloc;

esp_bootloader_esp_idf::esp_app_desc!();

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    rtt_target::rtt_init_defmt!();

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    // PSRAM 占用的引脚，不能当普通 GPIO 用
    let _gpio27 = peripherals.GPIO27;
    let _gpio28 = peripherals.GPIO28;
    let _gpio29 = peripherals.GPIO29;
    let _gpio30 = peripherals.GPIO30;
    let _gpio31 = peripherals.GPIO31;
    let _gpio32 = peripherals.GPIO32;
    let _gpio33 = peripherals.GPIO33;
    let _gpio34 = peripherals.GPIO34;
    let _gpio35 = peripherals.GPIO35;
    let _gpio36 = peripherals.GPIO36;
    let _gpio37 = peripherals.GPIO37;

    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 65536);

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0);

    info!("Embassy initialized!");

    // ── I²C + IRQ：MPR121（SDA=GPIO4, SCL=GPIO5, IRQ=GPIO6）────
    let i2c = I2c::new(
        peripherals.I2C0,
        I2cConfig::default().with_frequency(Rate::from_khz(50)),
    )
    .unwrap()
    .with_sda(peripherals.GPIO4)
    .with_scl(peripherals.GPIO5);

    let mut mpr = Mpr121::new(i2c, Mpr121Config::default()).with_irq(peripherals.GPIO6);
    mpr.init_with_retry(5).await.expect("MPR121 init failed");

    // ── RMT：板载 WS2812（GPIO48）──────────────────────────────
    let rmt = Rmt::new(peripherals.RMT, RmtConfig::default()).unwrap();
    let mut led = Ws2812::new(&rmt, peripherals.RMT_CH0, peripherals.GPIO48).unwrap();

    let _ = spawner;

    const SATURATION: u8 = 255;
    const BRIGHTNESS: u8 = 32;

    let mut hue: u16 = 0;
    led.set_hsv(Hsv::new(hue, SATURATION, BRIGHTNESS)).unwrap();

    info!("ready (MPR121 IRQ on GPIO6 -> WS2812 hue on GPIO48)");

    loop {
        let touched = mpr.wait_touched().await;
        if let Some(target_hue) = touched.position(359)
            && target_hue != hue
        {
            hue = target_hue;
            led.set_hsv(Hsv::new(hue, SATURATION, BRIGHTNESS)).unwrap();
            info!("touch mask=0x{:03x} -> WS2812 hue = {}", touched.raw(), hue);
        }
    }
}
