//! 动画线程：独占 PCA9685，执行 pose 和关键帧播放。

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use log::{info, warn};

use super::super::pca9685::Pca9685;
use super::interp;
use crate::servo::ServoAxis;
use yukumobotics_board::i2c_bus::SharedI2c;
use yukumobotics_board::safety;
use yukumobotics_platform::thread::{self as fw_thread, ThreadConfig};

pub use super::super::keyframe::Keyframe;

const TICK: Duration = Duration::from_millis(safety::FRAME_MS);

enum Command {
    Center {
        saved: Vec<ServoAxis>,
        reply: Sender<Result<(), String>>,
    },
    Pose {
        axes: Vec<(String, u32)>,
        reply: Sender<Result<(), String>>,
    },
    Animate {
        frames: Vec<Keyframe>,
        reply: Sender<Result<(), String>>,
    },
    Stop,
}

#[derive(Clone)]
pub struct ServoHandle {
    tx: Sender<Command>,
    ready: Arc<Mutex<bool>>,
}

impl ServoHandle {
    pub fn center(&self, saved: Vec<ServoAxis>) -> Result<(), String> {
        self.ensure_ready()?;
        let (reply, rx) = mpsc::channel();
        self.tx
            .send(Command::Center { saved, reply })
            .map_err(|_| "servo thread stopped".to_string())?;
        rx.recv().map_err(|_| "servo thread stopped".to_string())?
    }

    pub fn pose(&self, axes: Vec<(String, u32)>) -> Result<(), String> {
        self.ensure_ready()?;
        let (reply, rx) = mpsc::channel();
        self.tx
            .send(Command::Pose { axes, reply })
            .map_err(|_| "servo thread stopped".to_string())?;
        rx.recv().map_err(|_| "servo thread stopped".to_string())?
    }

    pub fn animate(&self, frames: Vec<Keyframe>) -> Result<(), String> {
        self.ensure_ready()?;
        let (reply, rx) = mpsc::channel();
        self.tx
            .send(Command::Animate { frames, reply })
            .map_err(|_| "servo thread stopped".to_string())?;
        rx.recv().map_err(|_| "servo thread stopped".to_string())?
    }

    pub fn stop(&self) {
        let _ = self.tx.send(Command::Stop);
    }

    fn ensure_ready(&self) -> Result<(), String> {
        if self.ready.lock().ok().is_some_and(|ready| *ready) {
            Ok(())
        } else {
            Err("servos unavailable".into())
        }
    }
}

pub fn start(
    pca: Option<Pca9685<'static, SharedI2c>>,
    axes: &'static [ServoAxis],
) -> Result<ServoHandle, String> {
    let (tx, rx) = mpsc::channel();
    let ready = Arc::new(Mutex::new(false));
    let ready_flag = Arc::clone(&ready);
    fw_thread::spawn(
        ThreadConfig::new("servo-anim", 8192).with_prio(4),
        move || {
            run(pca, rx, ready_flag, axes);
        },
    )?;
    Ok(ServoHandle { tx, ready })
}

fn run(
    pca: Option<Pca9685<'static, SharedI2c>>,
    rx: Receiver<Command>,
    ready: Arc<Mutex<bool>>,
    axes: &[ServoAxis],
) {
    let Some(mut driver) = pca else { return };
    if axes.is_empty() {
        warn!("no configured servos, OE stays high");
        return;
    }
    if let Ok(mut flag) = ready.lock() {
        *flag = true;
    }
    info!("{} servos ready, PWM off until first command", axes.len());
    let result = drive(&mut driver, rx, &mut axes.to_vec());
    if let Err(err) = driver.shutdown() {
        warn!("servo shutdown: {err}");
    }
    if let Ok(mut flag) = ready.lock() {
        *flag = false;
    }
    if let Err(err) = result {
        warn!("servo bus fault, PWM disabled until reboot: {err}");
    }
}

fn drive(
    driver: &mut Pca9685<'static, SharedI2c>,
    rx: Receiver<Command>,
    axes: &mut [ServoAxis],
) -> Result<(), esp_idf_svc::sys::EspError> {
    let mut current = [0u32; 16];
    for a in axes.iter() {
        current[a.channel as usize] = a.mid_us;
    }
    let mut mids = current;
    let mut target = current;
    // First command: arm one configured channel per 250 ms slot.
    // Never sleep through an interrupt during the 250 ms startup slots.
    let mut started = 0;
    let mut last_start = Instant::now();
    let mut pending = false;
    let mut centered_logged = false;
    let mut playing: Option<(Instant, Vec<Keyframe>)> = None;
    let mut next = Instant::now() + TICK;
    let mut health = Instant::now();
    loop {
        let lookup = |name: &str| {
            axes.iter()
                .find(|a| a.name == name)
                .ok_or_else(|| format!("unknown axis {name}"))
        };
        match rx.recv_timeout(next.saturating_duration_since(Instant::now())) {
            Ok(Command::Center { saved, reply }) => {
                // A new center can be tested without rebooting. Never apply a new
                // channel map or go beyond the currently armed mechanical limits.
                if saved.len() != axes.len()
                    || axes.iter().zip(&saved).any(|(a, s)| {
                        a.channel != s.channel
                            || !safety::valid_limits(a.min_us, s.mid_us, a.max_us)
                    })
                {
                    let _ = reply.send(Err("通道或限位已改变，请重启后测试".into()));
                    continue;
                }
                for (index, (a, s)) in axes.iter_mut().zip(saved).enumerate() {
                    a.mid_us = s.mid_us;
                    mids[a.channel as usize] = s.mid_us;
                    // Unarmed channels will start at the new midpoint, not the old one.
                    if index >= started {
                        current[a.channel as usize] = s.mid_us;
                    }
                }
                target = mids;
                playing = None;
                pending = true;
                let _ = reply.send(Ok(()));
            }
            Ok(Command::Pose { axes: pose, reply }) => {
                // Reject the whole request on a bad axis. Never partially apply it.
                let mut staged = current;
                if pose.is_empty() {
                    let _ = reply.send(Err("empty pose".into()));
                    continue;
                }
                let result = pose.iter().try_for_each(|(name, us)| {
                    let a = lookup(name)?;
                    staged[a.channel as usize] = interp::clamp_us(a, *us);
                    Ok(())
                });
                if result.is_ok() {
                    pending = true;
                    playing = None;
                    target = staged;
                }
                let _ = reply.send(result);
            }
            Ok(Command::Animate { mut frames, reply }) => {
                let result = if frames.is_empty() {
                    Err("empty animation".into())
                } else {
                    frames.iter_mut().try_for_each(|f| {
                        f.us = interp::clamp_us(lookup(&f.axis)?, f.us);
                        Ok(())
                    })
                };
                if result.is_ok() {
                    pending = true;
                    target = current;
                    playing = Some((Instant::now(), frames));
                }
                let _ = reply.send(result);
            }
            Ok(Command::Stop) => {
                playing = None;
                pending = false;
                started = 0;
                centered_logged = false;
                driver.shutdown()?;
                current = mids;
                target = mids;
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        }
        if Instant::now() < next {
            continue;
        }
        if started == 0 {
            if !pending {
                next = Instant::now() + TICK;
                continue;
            }
            driver.init_with_retry(1)?;
            driver.start_axes(axes)?;
            started = 1;
            last_start = Instant::now();
        }
        pending = false;
        if health.elapsed() >= Duration::from_millis(250) {
            driver.watchdog()?;
            health = Instant::now();
        }
        let slot_due = last_start.elapsed() >= Duration::from_millis(250);
        if !slot_due || started < axes.len() {
            if slot_due && started < axes.len() {
                let a = &axes[started];
                driver.write_axis(a.channel, a.mid_us)?;
                started += 1;
                last_start = Instant::now();
            }
            if let Some((origin, _)) = &mut playing {
                *origin = Instant::now();
            }
            next = Instant::now() + TICK;
            continue;
        }
        if !centered_logged {
            info!("servo channels armed");
            centered_logged = true;
        }
        if let Some((started, frames)) = &playing {
            let t = started.elapsed().as_millis().min(u32::MAX as u128) as u32;
            for (ch, us) in interp::sample(frames, t, axes) {
                target[ch as usize] = us;
            }
            if t >= interp::duration_ms(frames) {
                playing = None;
            }
        }
        for a in axes.iter() {
            let i = a.channel as usize;
            if current[i] != target[i] {
                current[i] = safety::slew(current[i], target[i]);
                driver.write_axis(a.channel, current[i])?;
            }
        }
        // No catch-up burst after a late I2C transaction or a queue flood.
        next = Instant::now() + TICK;
    }
}
