//! 输出硬件：灯、功放、舵机，以及对应执行器。

pub mod led;
pub mod max98357a;
pub mod pca9685;
pub mod servo;
pub mod sg90;
pub mod speech;
pub mod ws2812;

pub use led::LedActuator;
pub use servo::ServoActuator;
pub use speech::SpeechActuator;
