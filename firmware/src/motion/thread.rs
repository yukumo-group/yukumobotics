//! 动画线程：独占 PCA9685，执行 pose 和关键帧播放。

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use log::{info, warn};

use super::interp;
use crate::board::pca9685::Pca9685;
use crate::config::runtime;
use crate::thread::{self as fw_thread, ThreadConfig};

const TICK: Duration = Duration::from_millis(20);

#[derive(Clone, Debug)]
pub struct Keyframe {
    pub t_ms: u32,
    pub axis: String,
    pub us: u32,
}

enum Command {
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

pub fn start(pca: Option<Pca9685<'static>>) -> Result<ServoHandle, String> {
    let (tx, rx) = mpsc::channel();
    let ready = Arc::new(Mutex::new(pca.is_some()));
    let ready_flag = Arc::clone(&ready);
    fw_thread::spawn(
        ThreadConfig::new("servo-anim", 8192).with_prio(4),
        move || {
            run(pca, rx, ready_flag);
        },
    )?;
    Ok(ServoHandle { tx, ready })
}

fn run(mut pca: Option<Pca9685<'static>>, rx: Receiver<Command>, ready: Arc<Mutex<bool>>) {
    if let Some(driver) = pca.as_mut() {
        if let Err(err) = park_mids(driver) {
            warn!("servo park: {err}");
            pca = None;
            if let Ok(mut flag) = ready.lock() {
                *flag = false;
            }
        } else {
            info!("servo thread ready");
        }
    } else {
        warn!("servo thread idle: PCA9685 missing");
    }
    let mut playing: Option<(Instant, Vec<Keyframe>)> = None;
    loop {
        match rx.recv_timeout(TICK) {
            Ok(Command::Pose { axes, reply }) => {
                playing = None;
                let result = apply_pose(pca.as_mut(), &axes);
                let _ = reply.send(result);
            }
            Ok(Command::Animate { frames, reply }) => {
                let result = validate_frames(&frames);
                if result.is_ok() {
                    playing = Some((Instant::now(), frames));
                }
                let _ = reply.send(result);
            }
            Ok(Command::Stop) => {
                playing = None;
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        if let Some((started, frames)) = playing.as_ref() {
            let t_ms = started.elapsed().as_millis() as u32;
            if let Err(err) = apply_sample(pca.as_mut(), frames, t_ms) {
                warn!("servo animate: {err}");
                playing = None;
            } else if t_ms >= interp::duration_ms(frames) {
                playing = None;
            }
        }
    }
}

fn park_mids(pca: &mut Pca9685<'static>) -> Result<(), String> {
    for axis in runtime::snapshot().servos {
        pca.set_pulse_us(axis.channel, axis.mid_us)
            .map_err(|err| format!("park {}: {err}", axis.name))?;
    }
    pca.enable_outputs()
        .map_err(|err| format!("servo oe: {err}"))
}

fn apply_pose(pca: Option<&mut Pca9685<'static>>, axes: &[(String, u32)]) -> Result<(), String> {
    let pca = pca.ok_or_else(|| "servos unavailable".to_string())?;
    let cfg = runtime::snapshot();
    for (name, us) in axes {
        let axis = cfg
            .servos
            .iter()
            .find(|axis| axis.name == *name)
            .ok_or_else(|| format!("unknown axis {name}"))?;
        pca.set_pulse_us(axis.channel, interp::clamp_us(axis, *us))
            .map_err(|err| format!("pose {name}: {err}"))?;
    }
    Ok(())
}

fn apply_sample(
    pca: Option<&mut Pca9685<'static>>,
    frames: &[Keyframe],
    t_ms: u32,
) -> Result<(), String> {
    let pca = pca.ok_or_else(|| "servos unavailable".to_string())?;
    let axes = runtime::snapshot().servos;
    for (channel, us) in interp::sample(frames, t_ms, &axes) {
        pca.set_pulse_us(channel, us)
            .map_err(|err| format!("animate ch{channel}: {err}"))?;
    }
    Ok(())
}

fn validate_frames(frames: &[Keyframe]) -> Result<(), String> {
    if frames.is_empty() {
        return Err("empty animation".into());
    }
    let cfg = runtime::snapshot();
    for frame in frames {
        if !cfg.servos.iter().any(|axis| axis.name == frame.axis) {
            return Err(format!("unknown axis {}", frame.axis));
        }
    }
    Ok(())
}
