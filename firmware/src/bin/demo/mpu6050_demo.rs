//! MPU6050 姿态实验：cargo run --release --bin mpu6050_demo
//!
//! GY-521: VCC -> 3V3，GND -> GND，SCL -> GPIO4，SDA -> GPIO5，
//! AD0 -> GND（地址 0x68），INT -> GPIO10。XDA / XCL 悬空。
//! 可与 MPR121、PCA9685 共用 I²C。舵机可断开。板载 RGB: GPIO48。
//!
//! 上电后保持坐姿静止约 1 s 完成校零。随后分别试前倾、侧倒、抱起。
//! 默认把芯片 +X 当作本体前方；前倾时串口 pitch 应增大。

use std::thread;
use std::time::{Duration, Instant};

use esp_idf_svc::hal::i2c::{I2cConfig, I2cDriver};
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::hal::units::FromValueType;
use log::{info, warn};
use yukumobotics::config::{demo, pins};
use yukumobotics_input::mpu6050::{Mpu6050, Mpu6050Config, RestPose, Vec3};
use yukumobotics_output::ws2812::{Rgb, Ws2812};

const CALIB_SAMPLES: u16 = demo::mpu6050::CALIB_SAMPLES as u16;
const LOG_EVERY: Duration = Duration::from_millis(demo::mpu6050::LOG_EVERY_MS as u64);
const TILT_LPF: f32 = demo::mpu6050::TILT_LPF;
const LEAN_ENTER_DEG: f32 = demo::mpu6050::LEAN_ENTER_DEG;
const LEAN_EXIT_DEG: f32 = demo::mpu6050::LEAN_EXIT_DEG;
const FALL_ENTER_DEG: f32 = demo::mpu6050::FALL_ENTER_DEG;
const FALL_EXIT_DEG: f32 = demo::mpu6050::FALL_EXIT_DEG;
const PICKUP_ACCEL_G: f32 = demo::mpu6050::PICKUP_ACCEL_G;
const PICKUP_GYRO_DPS: f32 = demo::mpu6050::PICKUP_GYRO_DPS;
const PICKUP_HOLD: Duration = Duration::from_millis(demo::mpu6050::PICKUP_HOLD_MS as u64);

const REST_COLOR: Rgb = Rgb::new(
    demo::mpu6050::REST[0],
    demo::mpu6050::REST[1],
    demo::mpu6050::REST[2],
);
const LEAN_COLOR: Rgb = Rgb::new(
    demo::mpu6050::LEAN[0],
    demo::mpu6050::LEAN[1],
    demo::mpu6050::LEAN[2],
);
const FALL_COLOR: Rgb = Rgb::new(
    demo::mpu6050::FALL[0],
    demo::mpu6050::FALL[1],
    demo::mpu6050::FALL[2],
);
const PICKUP_COLOR: Rgb = Rgb::new(
    demo::mpu6050::PICKUP[0],
    demo::mpu6050::PICKUP[1],
    demo::mpu6050::PICKUP[2],
);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PoseEvent {
    Rest,
    LeanForward,
    SideFall,
    PickedUp,
}

impl PoseEvent {
    fn as_str(self) -> &'static str {
        match self {
            Self::Rest => "rest",
            Self::LeanForward => "lean_forward",
            Self::SideFall => "side_fall",
            Self::PickedUp => "picked_up",
        }
    }

    fn color(self) -> Rgb {
        match self {
            Self::Rest => REST_COLOR,
            Self::LeanForward => LEAN_COLOR,
            Self::SideFall => FALL_COLOR,
            Self::PickedUp => PICKUP_COLOR,
        }
    }
}

struct PoseDetector {
    event: PoseEvent,
    pitch_deg: f32,
    roll_deg: f32,
    pickup_until: Option<Instant>,
}

impl PoseDetector {
    fn new() -> Self {
        Self {
            event: PoseEvent::Rest,
            pitch_deg: 0.0,
            roll_deg: 0.0,
            pickup_until: None,
        }
    }

    fn update(&mut self, rest: RestPose, sample_accel: Vec3, sample_gyro: Vec3, now: Instant) {
        let (pitch, roll) = rest.tilt_deg(sample_accel);
        self.pitch_deg += TILT_LPF * (pitch - self.pitch_deg);
        self.roll_deg += TILT_LPF * (roll - self.roll_deg);

        let accel_dev = (sample_accel.norm() - rest.accel_g).abs();
        let gyro_mag = rest.unbiased_gyro(sample_gyro).norm();
        if accel_dev > PICKUP_ACCEL_G || gyro_mag > PICKUP_GYRO_DPS {
            self.pickup_until = Some(now + PICKUP_HOLD);
        }

        let fall = match self.event {
            PoseEvent::SideFall => self.roll_deg.abs() > FALL_EXIT_DEG,
            _ => self.roll_deg.abs() > FALL_ENTER_DEG,
        };
        let lean = match self.event {
            PoseEvent::LeanForward => self.pitch_deg > LEAN_EXIT_DEG,
            _ => self.pitch_deg > LEAN_ENTER_DEG && self.pitch_deg > self.roll_deg.abs(),
        };
        if fall || lean {
            self.pickup_until = None;
        }
        let picked = self.pickup_until.is_some_and(|until| now < until);

        self.event = if fall {
            PoseEvent::SideFall
        } else if lean {
            PoseEvent::LeanForward
        } else if picked {
            PoseEvent::PickedUp
        } else {
            PoseEvent::Rest
        };
    }
}

fn main() {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();
    yukumobotics_board::gpio_map::safe_start().expect("Rev.A output interlock");

    let peripherals = Peripherals::take().unwrap();

    let _psram_pins = (
        peripherals.pins.gpio27,
        peripherals.pins.gpio28,
        peripherals.pins.gpio29,
        peripherals.pins.gpio30,
        peripherals.pins.gpio31,
        peripherals.pins.gpio32,
        peripherals.pins.gpio33,
        peripherals.pins.gpio34,
        peripherals.pins.gpio35,
        peripherals.pins.gpio36,
        peripherals.pins.gpio37,
    );

    let mut led = Ws2812::new(peripherals.pins.gpio48).unwrap();
    led.off().unwrap();

    let i2c = I2cDriver::new(
        peripherals.i2c0,
        peripherals.pins.gpio4,
        peripherals.pins.gpio5,
        &I2cConfig::new().baudrate((pins::I2C_BAUD_KHZ as u32).kHz().into()),
    )
    .unwrap();

    let mut imu = Mpu6050::new(i2c, Mpu6050Config::default())
        .with_int(peripherals.pins.gpio10)
        .unwrap();
    imu.init_with_retry(5).expect("MPU6050 init failed");
    info!(
        "MPU6050 ready, WHO_AM_I=0x{:02X}, INT GPIO10, {} Hz",
        imu.who_am_i(),
        imu.config().sample_rate_hz
    );

    info!("Keep still for rest calibration");
    led.set_rgb(Rgb::new(8, 8, 8)).unwrap();
    let rest = imu
        .calibrate_rest(CALIB_SAMPLES)
        .expect("MPU6050 calibration failed");
    info!(
        "Rest calib: accel=[{:.3},{:.3},{:.3}] g |a|={:.3} gyro_bias=[{:.2},{:.2},{:.2}] dps",
        rest.mean_accel_g.x,
        rest.mean_accel_g.y,
        rest.mean_accel_g.z,
        rest.accel_g,
        rest.gyro_bias_dps.x,
        rest.gyro_bias_dps.y,
        rest.gyro_bias_dps.z
    );
    info!("Lean forward: pitch should increase. Side fall: |roll| should increase.");

    let mut detector = PoseDetector::new();
    let mut last_event = PoseEvent::Rest;
    let mut last_log = Instant::now() - LOG_EVERY;
    led.set_rgb(REST_COLOR).unwrap();

    loop {
        let sample = match imu.wait_sample() {
            Ok(sample) => sample,
            Err(e) => {
                warn!("MPU6050 read error: {:?}", e);
                thread::sleep(Duration::from_millis(20));
                continue;
            }
        };

        let now = Instant::now();
        detector.update(
            rest,
            Vec3::from_array(sample.accel_g),
            Vec3::from_array(sample.gyro_dps),
            now,
        );

        if detector.event != last_event {
            info!(
                "pose: {} pitch={:.1} roll={:.1}",
                detector.event.as_str(),
                detector.pitch_deg,
                detector.roll_deg
            );
            led.set_rgb(detector.event.color()).unwrap();
            last_event = detector.event;
        }

        if now.duration_since(last_log) >= LOG_EVERY {
            info!(
                "a=[{:.2},{:.2},{:.2}] g  gyr=[{:.1},{:.1},{:.1}] dps  t={:.1} C  pitch={:.1} roll={:.1} |a|={:.2} {}",
                sample.accel_g[0],
                sample.accel_g[1],
                sample.accel_g[2],
                sample.gyro_dps[0],
                sample.gyro_dps[1],
                sample.gyro_dps[2],
                sample.temp_c,
                detector.pitch_deg,
                detector.roll_deg,
                sample.accel_mag_g(),
                detector.event.as_str()
            );
            last_log = now;
        }
    }
}
