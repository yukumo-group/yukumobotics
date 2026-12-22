//! 常驻采集：持续读麦、对齐播放参考，经 AFE 输出消回声 PCM。

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use log::{error, info};

use super::afe::{AfeEngine, AfeFrame};
use super::inmp441::{Inmp441, pcm24_to_pcm16};
use super::reference::PlaybackReference;
use crate::config::barge_in;

#[derive(Clone)]
pub struct CaptureHandle {
    rx: Arc<std::sync::Mutex<Receiver<AfeFrame>>>,
}

impl CaptureHandle {
    pub fn start(mic: Inmp441<'static>, reference: PlaybackReference) -> Result<Self, String> {
        let afe = Arc::new(AfeEngine::new()?);
        let feed_size = afe.feed_size();
        info!("capture: afe feed_size={feed_size}");
        let (tx, rx) = mpsc::sync_channel::<AfeFrame>(8);
        let fetch_afe = Arc::clone(&afe);
        thread::Builder::new()
            .name("afe-fetch".into())
            .stack_size(barge_in::FETCH_STACK as usize)
            .spawn(move || fetch_loop(fetch_afe, tx))
            .map_err(|err| format!("afe fetch thread: {err}"))?;
        thread::Builder::new()
            .name("afe-feed".into())
            .stack_size(barge_in::CAPTURE_STACK as usize)
            .spawn(move || feed_loop(mic, reference, afe, feed_size))
            .map_err(|err| format!("afe feed thread: {err}"))?;
        Ok(Self {
            rx: Arc::new(std::sync::Mutex::new(rx)),
        })
    }

    pub fn recv(&self) -> Result<AfeFrame, String> {
        self.rx
            .lock()
            .map_err(|_| "capture lock poisoned".to_string())?
            .recv()
            .map_err(|_| "capture closed".to_string())
    }

    pub fn recv_timeout(&self, timeout: Duration) -> Result<Option<AfeFrame>, String> {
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
}

fn feed_loop(
    mic: Inmp441<'static>,
    reference: PlaybackReference,
    afe: Arc<AfeEngine>,
    feed_size: usize,
) {
    let mut stream = match mic.start() {
        Ok(stream) => stream,
        Err(err) => {
            error!("capture start: {err}");
            return;
        }
    };
    let mut scratch = [0u8; 1024];
    let mut mic_buf = Vec::with_capacity(feed_size);
    let mut ref_buf = vec![0i16; feed_size];
    loop {
        if let Err(err) = stream.read_samples(&mut scratch, |sample| {
            mic_buf.push(pcm24_to_pcm16(sample));
        }) {
            error!("capture read: {err}");
            continue;
        }
        while mic_buf.len() >= feed_size {
            reference.pop_exact(&mut ref_buf);
            if let Err(err) = afe.feed(&mic_buf[..feed_size], &ref_buf) {
                error!("afe feed: {err}");
            }
            mic_buf.drain(..feed_size);
        }
    }
}

fn fetch_loop(afe: Arc<AfeEngine>, tx: mpsc::SyncSender<AfeFrame>) {
    loop {
        match afe.fetch(100) {
            Ok(Some(frame)) if !frame.pcm.is_empty() => {
                if tx.send(frame).is_err() {
                    return;
                }
            }
            Ok(_) => {}
            Err(err) => error!("afe fetch: {err}"),
        }
    }
}
