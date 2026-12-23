//! 一句捕获和识别。唤醒后和跟听共用这一轮。

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use log::{error, info, warn};

use crate::audio::capture::CaptureHandle;
use crate::audio::frame::CaptureFrame;
use crate::audio::record::PsramPcmBuffer;
use crate::audio::vad::VadCapture;
use crate::diag;

mod stream;

pub use stream::{AsrPrefetch, prefetch as prefetch_asr};

pub struct UtteranceResult {
    pub text: Option<String>,
}

pub fn capture_utterance(
    capture_rx: &CaptureHandle,
    recording: &mut PsramPcmBuffer,
    noise: u32,
    preroll: &[i16],
    follow_up: bool,
    prefetch: Option<AsrPrefetch>,
) -> UtteranceResult {
    recording.begin_utterance();
    let shared = recording.share();
    let publisher = recording.share();
    let transcript = Arc::new(Mutex::new(String::new()));
    let worker_transcript = Arc::clone(&transcript);
    let worker = stream::start_stream(shared, worker_transcript, prefetch);

    let mut capture = VadCapture::new(recording, noise);
    capture.set_follow_up(follow_up);
    capture.set_publisher(publisher);
    ingest_pcm(&mut capture, preroll, true);
    while !capture.finished() {
        apply_asr_text(&mut capture, &transcript);
        match capture_rx.recv_timeout(Duration::from_millis(40)) {
            Ok(Some(frame)) => {
                ingest_frame(&mut capture, frame);
                loop {
                    match capture_rx.try_recv() {
                        Ok(Some(frame)) => ingest_frame(&mut capture, frame),
                        Ok(None) => break,
                        Err(err) => {
                            error!("capture: {err}");
                            break;
                        }
                    }
                }
            }
            Ok(None) => {}
            Err(err) => {
                error!("capture: {err}");
                break;
            }
        }

        apply_asr_text(&mut capture, &transcript);
        capture.poll_timeout();
    }

    let recorded = capture.recorded();
    let utterance = capture.finish();
    recording.finish_utterance(recorded);
    if utterance.heard_speech && utterance.samples > 0 {
        crate::timing::mark_speech_end();
    }
    if !utterance.heard_speech || utterance.samples == 0 {
        if follow_up {
            info!("no speech after reply");
        } else {
            warn!("no speech after wake");
        }
        let _ = wait_asr_worker(capture_rx, worker);
        log_after_utterance();
        return UtteranceResult { text: None };
    }

    let asr_result = wait_asr_worker(capture_rx, worker);
    log_after_utterance();
    match asr_result {
        Ok(text) => {
            info!("asr: done");
            if text.trim().is_empty() {
                warn!("asr: empty transcript");
                UtteranceResult { text: None }
            } else {
                UtteranceResult { text: Some(text) }
            }
        }
        Err(err) => {
            error!("asr: {err}");
            UtteranceResult { text: None }
        }
    }
}

fn log_after_utterance() {
    diag::log_stacks("after utterance");
    diag::log_heap("after utterance");
}

fn apply_asr_text(capture: &mut VadCapture<'_>, transcript: &Mutex<String>) {
    if let Ok(text) = transcript.lock() {
        capture.note_asr_text(&text);
    }
}

fn ingest_frame(capture: &mut VadCapture<'_>, frame: CaptureFrame) {
    ingest_pcm(capture, &frame.pcm, false);
}

fn ingest_pcm(capture: &mut VadCapture<'_>, pcm: &[i16], mark_speech: bool) {
    if pcm.is_empty() {
        return;
    }
    if mark_speech {
        capture.mark_started();
    }
    capture.push_pcm16_slice(pcm);
}

fn wait_asr_worker(
    capture_rx: &CaptureHandle,
    worker: thread::JoinHandle<Result<String, String>>,
) -> Result<String, String> {
    loop {
        match capture_rx.recv_timeout(Duration::from_millis(20)) {
            Ok(Some(_)) => drain_capture(capture_rx),
            Ok(None) => {}
            Err(err) => error!("capture: {err}"),
        }
        if worker.is_finished() {
            return match worker.join() {
                Ok(result) => result,
                Err(_) => Err("asr stream thread panicked".into()),
            };
        }
    }
}

fn drain_capture(capture_rx: &CaptureHandle) {
    while let Ok(Some(_)) = capture_rx.try_recv() {}
}
