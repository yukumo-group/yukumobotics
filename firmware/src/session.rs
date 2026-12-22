//! 一句捕获和识别。唤醒后、跟听和打断后的重听共用这一轮。

use std::thread::{self, JoinHandle};

use log::{error, info, warn};

use crate::audio::capture::CaptureHandle;
use crate::audio::utterance::{PsramPcmBuffer, VadCapture};
use crate::cloud::asr::AsrSession;
use crate::config::asr;

pub struct UtteranceResult {
    pub text: Option<String>,
}

pub fn capture_utterance(
    capture_rx: &CaptureHandle,
    recording: &mut PsramPcmBuffer,
    noise: u32,
    preroll: &[i16],
    follow_up: bool,
) -> UtteranceResult {
    let mut connect = Some(
        thread::Builder::new()
            .name("asr-conn".into())
            .stack_size(asr::CONNECT_THREAD_STACK)
            .spawn(AsrSession::connect)
            .expect("asr connect thread"),
    );
    let mut session: Option<AsrSession> = None;
    let mut asr_error: Option<String> = None;

    let mut capture = VadCapture::new(recording, noise);
    capture.push_pcm16_slice(preroll);
    if !preroll.is_empty() {
        capture.note_afe_speech(true);
    }
    while !capture.finished() {
        match capture_rx.recv() {
            Ok(frame) => {
                capture.note_afe_speech(frame.speech);
                capture.push_pcm16_slice(&frame.pcm);
            }
            Err(err) => {
                error!("capture: {err}");
                break;
            }
        }

        if asr_error.is_none()
            && let Err(err) = take_connected_session(&mut connect, &mut session)
        {
            asr_error = Some(err);
        }
        if asr_error.is_none()
            && let Some(active) = session.as_mut()
        {
            if let Err(err) = active.pump(capture.pcm(), false) {
                asr_error = Some(err);
            } else if let Err(err) = active.poll() {
                asr_error = Some(err);
            } else {
                capture.note_asr_text(active.transcript());
            }
        }
        capture.poll_timeout();
    }

    let utterance = capture.finish();
    if !utterance.heard_speech || utterance.samples == 0 {
        if follow_up {
            info!("no speech after reply");
        } else {
            warn!("no speech after wake");
        }
        drop(session);
        if let Some(handle) = connect.take() {
            let _ = handle.join();
        }
        return UtteranceResult { text: None };
    }

    if asr_error.is_none()
        && let Err(err) = wait_connected_session(&mut connect, &mut session)
    {
        asr_error = Some(err);
    }
    let asr_result = if let Some(err) = asr_error {
        Err(err)
    } else if let Some(active) = session.as_mut() {
        active
            .push_pcm(&recording[..utterance.samples], true)
            .and_then(|_| active.finish())
    } else {
        Err("session missing".into())
    };
    drop(session.take());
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

fn take_connected_session(
    connect: &mut Option<JoinHandle<Result<AsrSession, String>>>,
    session: &mut Option<AsrSession>,
) -> Result<(), String> {
    if session.is_some() {
        return Ok(());
    }
    let Some(handle) = connect.as_ref() else {
        return Ok(());
    };
    if !handle.is_finished() {
        return Ok(());
    }
    wait_connected_session(connect, session)
}

fn wait_connected_session(
    connect: &mut Option<JoinHandle<Result<AsrSession, String>>>,
    session: &mut Option<AsrSession>,
) -> Result<(), String> {
    if session.is_some() {
        return Ok(());
    }
    let Some(handle) = connect.take() else {
        return Err("asr: connect thread missing".into());
    };
    match handle.join() {
        Ok(Ok(connected)) => {
            *session = Some(connected);
            Ok(())
        }
        Ok(Err(err)) => Err(err),
        Err(_) => Err("connect thread panicked".into()),
    }
}
