//! ASR 推流线程：可复用播放排空期间预连好的 WebSocket。

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use esp_idf_svc::sys::{MALLOC_CAP_8BIT, MALLOC_CAP_SPIRAM};
use log::warn;

use crate::tuning::asr;
use yukumobotics_asr::AsrSession;
use yukumobotics_input::record::SharedPcm;
use yukumobotics_platform::thread::{self as fw_thread, ThreadConfig};

pub struct AsrPrefetch {
    handle: thread::JoinHandle<Result<AsrSession, String>>,
}

pub fn prefetch() -> AsrPrefetch {
    let handle = spawn_connect_thread(connect_asr_with_retry).expect("asr prefetch thread");
    AsrPrefetch { handle }
}

pub fn start_stream(
    pcm: SharedPcm,
    transcript: Arc<Mutex<String>>,
    prefetch: Option<AsrPrefetch>,
) -> thread::JoinHandle<Result<String, String>> {
    spawn_stream_thread(move || asr_stream_loop(pcm, transcript, prefetch))
        .expect("asr stream thread")
}

fn spawn_connect_thread<F>(
    work: F,
) -> Result<thread::JoinHandle<Result<AsrSession, String>>, String>
where
    F: FnOnce() -> Result<AsrSession, String> + Send + 'static,
{
    fw_thread::spawn_joinable(
        ThreadConfig::new("asr-prefetch", asr::CONNECT_THREAD_STACK)
            .with_core(asr::STREAM_CORE as i32)
            .with_prio(asr::STREAM_PRIO as usize)
            .with_stack_caps(MALLOC_CAP_SPIRAM | MALLOC_CAP_8BIT),
        work,
    )
}

fn spawn_stream_thread<F>(work: F) -> Result<thread::JoinHandle<Result<String, String>>, String>
where
    F: FnOnce() -> Result<String, String> + Send + 'static,
{
    fw_thread::spawn_joinable(
        ThreadConfig::new("asr-stream", asr::CONNECT_THREAD_STACK)
            .with_core(asr::STREAM_CORE as i32)
            .with_prio(asr::STREAM_PRIO as usize)
            .with_stack_caps(MALLOC_CAP_SPIRAM | MALLOC_CAP_8BIT),
        work,
    )
}

fn connect_asr_with_retry() -> Result<AsrSession, String> {
    let mut last_err = String::from("asr: connect failed");
    for attempt in 1..=3 {
        match AsrSession::connect() {
            Ok(session) => return Ok(session),
            Err(err) => {
                warn!("asr: connect attempt {attempt} failed: {err}");
                last_err = err;
                if attempt < 3 {
                    thread::sleep(Duration::from_millis(300));
                }
            }
        }
    }
    Err(last_err)
}

fn take_session(prefetch: Option<AsrPrefetch>) -> Result<AsrSession, String> {
    let Some(prefetch) = prefetch else {
        return connect_asr_with_retry();
    };
    match prefetch.handle.join() {
        Ok(Ok(session)) if session.is_connected() => Ok(session),
        Ok(Ok(_)) => {
            warn!("asr: prefetch disconnected, reconnect");
            connect_asr_with_retry()
        }
        Ok(Err(err)) => {
            warn!("asr: prefetch failed: {err}");
            connect_asr_with_retry()
        }
        Err(_) => Err("asr prefetch thread panicked".into()),
    }
}

fn asr_stream_loop(
    pcm: SharedPcm,
    transcript: Arc<Mutex<String>>,
    prefetch: Option<AsrPrefetch>,
) -> Result<String, String> {
    let mut session = take_session(prefetch)?;
    let mut last_pump = Instant::now();
    loop {
        let done = pcm.is_done();
        let samples = pcm.pcm();
        // 豆包建议分包间隔 100~200 ms，追赶积压时也不要连发。
        if done {
            let result = session
                .push_pcm(samples, true)
                .and_then(|_| session.finish());
            if let Ok(text) = &result {
                publish_transcript(&transcript, text);
            }
            return result;
        }
        if last_pump.elapsed() >= Duration::from_millis(asr::CHUNK_MS as u64 / 2) {
            session.pump(samples, false)?;
            last_pump = Instant::now();
        }
        session.poll()?;
        publish_transcript(&transcript, session.transcript());
        thread::sleep(Duration::from_millis(20));
    }
}

fn publish_transcript(transcript: &Mutex<String>, text: &str) {
    if let Ok(mut slot) = transcript.lock() {
        if *slot == text {
            return;
        }
        slot.clear();
        slot.push_str(text);
        drop(slot);
        crate::context::preview(text);
    }
}
