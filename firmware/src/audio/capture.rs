//! 常驻采集：持续读麦，把 PCM16 帧送给唤醒和录音。

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, TryRecvError, TrySendError};
use std::thread;
use std::time::Duration;

use log::{error, info, warn};

use super::frame::CaptureFrame;
use crate::config::capture;
use crate::diag;
use crate::thread::{self as fw_thread, ThreadConfig};
use yukumobotics_input::inmp441::{Inmp441, pcm24_to_pcm16};

#[derive(Clone)]
pub struct CaptureHandle {
    rx: Arc<std::sync::Mutex<Receiver<CaptureFrame>>>,
}

impl CaptureHandle {
    pub fn start(mic: Inmp441<'static>) -> Result<Self, String> {
        let frame_samples = capture::FRAME_SAMPLES;
        info!("capture: frame_samples={frame_samples}");
        let (tx, rx) = mpsc::sync_channel::<CaptureFrame>(capture::FRAME_QUEUE);
        fw_thread::spawn(
            ThreadConfig::new("mic-capture", capture::STACK)
                .with_core(capture::CORE as i32)
                .with_prio(capture::PRIO as usize),
            move || capture_loop(mic, frame_samples, tx),
        )?;
        diag::log_heap("after capture thread");
        Ok(Self {
            rx: Arc::new(std::sync::Mutex::new(rx)),
        })
    }

    pub fn recv_timeout(&self, timeout: Duration) -> Result<Option<CaptureFrame>, String> {
        match self
            .rx
            .lock()
            .map_err(|_| "capture lock poisoned".to_string())?
            .recv_timeout(timeout)
        {
            Ok(frame) => Ok(Some(frame)),
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(RecvTimeoutError::Disconnected) => Err("capture closed".into()),
        }
    }

    pub fn try_recv(&self) -> Result<Option<CaptureFrame>, String> {
        match self
            .rx
            .lock()
            .map_err(|_| "capture lock poisoned".to_string())?
            .try_recv()
        {
            Ok(frame) => Ok(Some(frame)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err("capture closed".into()),
        }
    }
}

fn capture_loop(mic: Inmp441<'static>, frame_samples: usize, tx: mpsc::SyncSender<CaptureFrame>) {
    let mut stream = match mic.start() {
        Ok(stream) => stream,
        Err(err) => {
            error!("capture start: {err}");
            return;
        }
    };
    let mut scratch = [0u8; 1024];
    let mut pcm = Vec::with_capacity(frame_samples);
    let mut dropped = 0u32;
    loop {
        if let Err(err) = stream.read_samples(&mut scratch, |sample| {
            pcm.push(pcm24_to_pcm16(sample));
        }) {
            error!("capture read: {err}");
            continue;
        }
        while pcm.len() >= frame_samples {
            let Some(pcm_frame) =
                crate::audio::frame::PsramSamples::from_slice(&pcm[..frame_samples])
            else {
                error!("capture: PSRAM frame allocate failed");
                return;
            };
            let frame = CaptureFrame { pcm: pcm_frame };
            if !send_frame(&tx, frame, &mut dropped) {
                return;
            }
            pcm.drain(..frame_samples);
            thread::yield_now();
        }
    }
}

fn send_frame(tx: &mpsc::SyncSender<CaptureFrame>, frame: CaptureFrame, dropped: &mut u32) -> bool {
    match tx.try_send(frame) {
        Ok(()) => true,
        Err(TrySendError::Full(_)) => {
            *dropped = dropped.saturating_add(1);
            if *dropped == 1 || dropped.is_multiple_of(32) {
                warn!("capture: dropped {dropped} frames; capture queue full");
            }
            true
        }
        Err(TrySendError::Disconnected(_)) => false,
    }
}
