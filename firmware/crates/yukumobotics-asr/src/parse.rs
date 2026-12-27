//! 豆包 ASR 回包解析与转写拼接。

use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use log::warn;

use crate::proto::{
    COMPRESS_NONE, FLAG_LAST_NEG_SEQ, FLAG_LAST_NO_SEQ, MSG_ERROR, MSG_FULL_SERVER,
};
use crate::session::WsEvent;

#[derive(Eq, PartialEq)]
pub(crate) enum RecvState {
    Continue,
    Last,
    Closed,
}

pub(crate) fn drain_results(
    rx: &mpsc::Receiver<WsEvent>,
    transcript: &mut String,
) -> Result<RecvState, String> {
    let mut state = RecvState::Continue;
    loop {
        match rx.try_recv() {
            Ok(WsEvent::Binary(frame)) => {
                if parse_server_frame(&frame, transcript)? == RecvState::Last {
                    state = RecvState::Last;
                }
            }
            Ok(WsEvent::Closed) | Err(mpsc::TryRecvError::Disconnected) => {
                return Ok(RecvState::Closed);
            }
            Ok(WsEvent::Connected) => {}
            Err(mpsc::TryRecvError::Empty) => break,
        }
    }
    Ok(state)
}

pub(crate) fn recv_result(
    rx: &mpsc::Receiver<WsEvent>,
    wait: Duration,
    transcript: &mut String,
) -> Result<RecvState, String> {
    match rx.recv_timeout(wait) {
        Ok(WsEvent::Binary(frame)) => parse_server_frame(&frame, transcript),
        Ok(WsEvent::Closed) => Ok(RecvState::Closed),
        Ok(WsEvent::Connected) => Ok(RecvState::Continue),
        Err(RecvTimeoutError::Timeout) => Ok(RecvState::Continue),
        Err(RecvTimeoutError::Disconnected) => Ok(RecvState::Closed),
    }
}

fn parse_server_frame(frame: &[u8], transcript: &mut String) -> Result<RecvState, String> {
    if frame.len() < 4 {
        return Err("short websocket frame".into());
    }
    let msg_type = frame[1] >> 4;
    let flags = frame[1] & 0x0f;
    let compress = frame[2] & 0x0f;
    let mut offset = 4usize;

    if msg_type == MSG_ERROR {
        if frame.len() < 12 {
            return Err("short asr error frame".into());
        }
        let code = u32::from_be_bytes(frame[4..8].try_into().unwrap());
        let size = u32::from_be_bytes(frame[8..12].try_into().unwrap()) as usize;
        let end = (12 + size).min(frame.len());
        let message = String::from_utf8_lossy(&frame[12..end]);
        return Err(format!("asr error {code}: {message}"));
    }

    if msg_type != MSG_FULL_SERVER {
        return Ok(RecvState::Continue);
    }

    if flags & 0b0001 != 0 {
        if frame.len() < offset + 4 {
            return Err("missing asr sequence".into());
        }
        offset += 4;
    }
    if frame.len() < offset + 4 {
        return Err("missing asr payload size".into());
    }
    let size = u32::from_be_bytes(frame[offset..offset + 4].try_into().unwrap()) as usize;
    offset += 4;
    let end = offset.saturating_add(size).min(frame.len());
    let payload = &frame[offset..end];
    if compress != COMPRESS_NONE {
        return Err("asr response used compression".into());
    }
    let json = String::from_utf8_lossy(payload);
    if let Some(text) = result_text(&json) {
        emit_transcript(transcript, text);
    } else if json.contains("\"code\"") && !json.contains("20000000") {
        warn!("asr payload: {json}");
    }

    if flags == FLAG_LAST_NEG_SEQ
        || flags == FLAG_LAST_NO_SEQ
        || json.contains("\"is_last_package\":true")
    {
        Ok(RecvState::Last)
    } else {
        Ok(RecvState::Continue)
    }
}

fn emit_transcript(transcript: &mut String, text: String) {
    if text.is_empty() || text == *transcript {
        return;
    }
    crate::print_progress(&text);
    *transcript = text;
}

fn result_text(json: &str) -> Option<String> {
    let result = json.find("\"result\"")?;
    json_string_field(&json[result..], "text")
}

fn json_string_field(json: &str, field: &str) -> Option<String> {
    let key = format!("\"{field}\"");
    let idx = json.find(&key)?;
    let after_colon = json[idx + key.len()..].trim_start().strip_prefix(':')?;
    let body = after_colon.trim_start().strip_prefix('"')?;
    Some(unescape_json_string(body))
}

fn unescape_json_string(input: &str) -> String {
    let mut out = String::new();
    let mut chars = input.chars();
    while let Some(ch) = chars.next() {
        if ch == '"' {
            break;
        }
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('"') => out.push('"'),
            Some('\\') => out.push('\\'),
            Some('/') => out.push('/'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some('u') => {
                let hex: String = chars.by_ref().take(4).collect();
                if let Ok(code) = u32::from_str_radix(&hex, 16)
                    && let Some(decoded) = char::from_u32(code)
                {
                    out.push(decoded);
                }
            }
            Some(other) => out.push(other),
            None => break,
        }
    }
    out
}
