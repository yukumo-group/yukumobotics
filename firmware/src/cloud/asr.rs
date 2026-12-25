//! 豆包双向流式语音识别：边录边把 PCM 经 WebSocket 转写，串口打印文本。

use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use esp_idf_svc::sys::{
    MALLOC_CAP_INTERNAL, heap_caps_get_free_size, heap_caps_get_largest_free_block,
};
use esp_idf_svc::ws::client::{
    EspWebSocketClient, EspWebSocketClientConfig, EspWebSocketTransport, FrameType,
    WebSocketEventType,
};
use log::{info, warn};

use super::secrets;
use crate::audio::record::SAMPLE_RATE;
use crate::config::asr;

const ASR_URL: &str = asr::URL;
const RESOURCE_ID: &str = asr::RESOURCE_ID;
const CHUNK_SAMPLES: usize = SAMPLE_RATE as usize * asr::CHUNK_MS as usize / 1000;
fn connect_timeout() -> Duration {
    Duration::from_millis(crate::config::snapshot().asr.connect_timeout_ms as u64)
}

fn result_timeout() -> Duration {
    Duration::from_millis(crate::config::snapshot().asr.result_timeout_ms as u64)
}

fn network_timeout() -> Duration {
    Duration::from_millis(crate::config::snapshot().asr.network_timeout_ms as u64)
}
const MAX_WS_CHUNK: usize = asr::MAX_WS_CHUNK;
const MAX_WS_FRAME: usize = asr::MAX_WS_FRAME;

const MSG_FULL_CLIENT: u8 = 0b0001;
const MSG_AUDIO_ONLY: u8 = 0b0010;
const MSG_FULL_SERVER: u8 = 0b1001;
const MSG_ERROR: u8 = 0b1111;
const FLAG_LAST_NO_SEQ: u8 = 0b0010;
const FLAG_LAST_NEG_SEQ: u8 = 0b0011;
const SERIAL_JSON: u8 = 0b0001;
const COMPRESS_NONE: u8 = 0b0000;

enum WsEvent {
    Connected,
    Binary(Vec<u8>),
    Closed,
}

pub struct AsrSession {
    client: Option<EspWebSocketClient<'static>>,
    rx: mpsc::Receiver<WsEvent>,
    started: bool,
    sent: usize,
    last_sent: bool,
    transcript: String,
    saw_last: bool,
    payload: Vec<u8>,
    frame: Vec<u8>,
}

impl AsrSession {
    pub fn connect() -> Result<Self, String> {
        let voice_key = secrets::voice_api_key();
        if voice_key.is_empty() {
            return Err("VOICE_API_KEY missing".into());
        }

        let request_id = request_id();
        let headers = format!(
            "X-Api-Key: {voice_key}\r\nX-Api-Resource-Id: {RESOURCE_ID}\r\nX-Api-Request-Id: {request_id}\r\nX-Api-Connect-Id: {request_id}\r\nX-Api-Sequence: -1\r\n"
        );
        let config = EspWebSocketClientConfig {
            disable_auto_reconnect: true,
            transport: EspWebSocketTransport::TransportOverSSL,
            headers: Some(headers.as_str()),
            buffer_size: asr::BUFFER_SIZE,
            task_stack: asr::TASK_STACK,
            skip_cert_common_name_check: true,
            network_timeout_ms: network_timeout(),
            ..Default::default()
        };

        info!(
            "asr: connect {ASR_URL} heap_internal={} largest={}",
            unsafe { heap_caps_get_free_size(MALLOC_CAP_INTERNAL) },
            unsafe { heap_caps_get_largest_free_block(MALLOC_CAP_INTERNAL) }
        );
        let (tx, rx) = mpsc::channel();
        // 事件回调里立刻拷贝 payload，避免跨线程使用已失效的接收缓冲。
        let mut assembled = Vec::new();
        let client = EspWebSocketClient::new(ASR_URL, &config, connect_timeout(), move |event| {
            let Ok(event) = event else {
                return;
            };
            match event.event_type {
                WebSocketEventType::Connected => {
                    let _ = tx.send(WsEvent::Connected);
                }
                WebSocketEventType::Binary(message) | WebSocketEventType::Text(message) => {
                    let chunk = message.data();
                    if chunk.len() > MAX_WS_CHUNK {
                        warn!("asr websocket chunk too large: {}", chunk.len());
                        assembled.clear();
                        return;
                    }
                    if message.is_first() {
                        assembled.clear();
                    }
                    if assembled.len().saturating_add(chunk.len()) > MAX_WS_FRAME {
                        warn!("asr websocket frame too large");
                        assembled.clear();
                        return;
                    }
                    assembled.extend_from_slice(chunk);
                    if message.is_last() {
                        let _ = tx.send(WsEvent::Binary(assembled.clone()));
                    }
                }
                WebSocketEventType::Close(_)
                | WebSocketEventType::Closed
                | WebSocketEventType::Disconnected => {
                    let _ = tx.send(WsEvent::Closed);
                }
                _ => {}
            }
        })
        .map_err(|e| format!("websocket client: {e}"))?;

        wait_connected(&client, &rx)?;
        if !client.is_connected() {
            return Err("websocket client is not connected".into());
        }
        Ok(Self {
            client: Some(client),
            rx,
            started: false,
            sent: 0,
            last_sent: false,
            transcript: String::new(),
            saw_last: false,
            payload: Vec::new(),
            frame: Vec::new(),
        })
    }

    fn client(&mut self) -> Result<&mut EspWebSocketClient<'static>, String> {
        self.client
            .as_mut()
            .ok_or_else(|| "websocket client already closed".into())
    }

    pub fn is_connected(&self) -> bool {
        self.client
            .as_ref()
            .is_some_and(EspWebSocketClient::is_connected)
    }

    pub fn transcript(&self) -> &str {
        &self.transcript
    }

    pub fn begin(&mut self) -> Result<(), String> {
        if self.started {
            return Ok(());
        }
        if !self.is_connected() {
            return Err("websocket client is not connected".into());
        }
        send_full_request(self.client()?)?;
        self.started = true;
        info!("asr: streaming transcript");
        Ok(())
    }

    /// 发送一块待传音频。录音过程中 `end=false`，每次最多发 200 ms，方便主循环继续抽麦克风。
    pub fn pump(&mut self, pcm: &[i16], end: bool) -> Result<(), String> {
        self.begin()?;
        match drain_results(&self.rx, &mut self.transcript)? {
            RecvState::Last => self.saw_last = true,
            RecvState::Closed => {
                return Err("websocket closed while sending audio".into());
            }
            RecvState::Continue => {}
        }

        if self.last_sent {
            return Ok(());
        }
        let remaining = pcm.len().saturating_sub(self.sent);
        if remaining == 0 {
            if end {
                let client = self
                    .client
                    .as_mut()
                    .ok_or_else(|| "websocket client already closed".to_string())?;
                send_audio(client, &[], true, &mut self.payload, &mut self.frame)?;
                self.last_sent = true;
            }
            return Ok(());
        }
        if !end && remaining < CHUNK_SAMPLES {
            return Ok(());
        }
        let take = remaining.min(CHUNK_SAMPLES);
        let start = self.sent;
        let last = end && start + take == pcm.len();
        let client = self
            .client
            .as_mut()
            .ok_or_else(|| "websocket client already closed".to_string())?;
        send_audio(
            client,
            &pcm[start..start + take],
            last,
            &mut self.payload,
            &mut self.frame,
        )?;
        self.sent += take;
        self.last_sent = last;
        Ok(())
    }

    pub fn push_pcm(&mut self, pcm: &[i16], end: bool) -> Result<(), String> {
        loop {
            let before = self.sent;
            let last_before = self.last_sent;
            self.pump(pcm, end)?;
            if self.last_sent {
                break;
            }
            if !end && (self.sent == before || pcm.len().saturating_sub(self.sent) < CHUNK_SAMPLES)
            {
                break;
            }
            if end && self.sent == before && self.last_sent == last_before {
                break;
            }
        }
        Ok(())
    }

    pub fn poll(&mut self) -> Result<(), String> {
        match drain_results(&self.rx, &mut self.transcript)? {
            RecvState::Last => self.saw_last = true,
            RecvState::Closed if !self.saw_last && self.started => {
                return Err("websocket closed while sending audio".into());
            }
            _ => {}
        }
        Ok(())
    }

    pub fn finish(&mut self) -> Result<String, String> {
        if self.saw_last {
            return Ok(self.take_transcript());
        }
        let deadline = Instant::now() + result_timeout();
        while Instant::now() < deadline {
            match recv_result(&self.rx, Duration::from_millis(50), &mut self.transcript)? {
                RecvState::Last => {
                    self.saw_last = true;
                    break;
                }
                RecvState::Continue => {}
                RecvState::Closed => {
                    if !self.saw_last {
                        return Err("websocket closed before final transcript".into());
                    }
                    break;
                }
            }
        }

        if !self.saw_last {
            warn!("asr: final package not received");
        }
        Ok(self.take_transcript())
    }

    fn take_transcript(&self) -> String {
        if self.transcript.is_empty() {
            warn!("asr: empty transcript");
        } else {
            info!("asr: {}", self.transcript);
        }
        self.transcript.clone()
    }

    pub fn transcribe_and_print(&mut self, pcm: &[i16]) -> Result<String, String> {
        if pcm.is_empty() {
            return Err("empty utterance".into());
        }
        self.push_pcm(pcm, true)?;
        self.finish()
    }
}

impl Drop for AsrSession {
    fn drop(&mut self) {
        let Some(client) = self.client.take() else {
            return;
        };
        // 服务端先断开时，库 Drop 仍会 close，并打出 warning / ESP_FAIL。
        set_ws_client_logs(false);
        drop(client);
        set_ws_client_logs(true);
    }
}

fn set_ws_client_logs(enabled: bool) {
    let level = if enabled {
        esp_idf_svc::sys::esp_log_level_t_ESP_LOG_INFO
    } else {
        esp_idf_svc::sys::esp_log_level_t_ESP_LOG_NONE
    };
    unsafe {
        esp_idf_svc::sys::esp_log_level_set(c"websocket_client".as_ptr(), level);
        esp_idf_svc::sys::esp_log_level_set(c"transport_ws".as_ptr(), level);
        esp_idf_svc::sys::esp_log_level_set(c"esp_idf_svc::ws::client".as_ptr(), level);
    }
}

pub fn transcribe_and_print(pcm: &[i16]) -> Result<String, String> {
    let mut session = AsrSession::connect()?;
    session.transcribe_and_print(pcm)
}

fn wait_connected(
    client: &EspWebSocketClient<'_>,
    rx: &mpsc::Receiver<WsEvent>,
) -> Result<(), String> {
    let deadline = Instant::now() + connect_timeout();
    while Instant::now() < deadline {
        match rx.recv_timeout(Duration::from_millis(50)) {
            Ok(WsEvent::Connected) => {
                info!("asr: websocket connected");
                return Ok(());
            }
            Ok(WsEvent::Closed) => return Err("websocket closed before connect".into()),
            Ok(WsEvent::Binary(_)) => {}
            Err(RecvTimeoutError::Timeout) => {
                if client.is_connected() {
                    info!("asr: websocket connected");
                    return Ok(());
                }
            }
            Err(RecvTimeoutError::Disconnected) => {
                return Err("websocket receiver stopped".into());
            }
        }
    }
    Err("websocket connect timeout".into())
}

fn send_full_request(client: &mut EspWebSocketClient<'_>) -> Result<(), String> {
    let payload = br#"{"user":{"uid":"yukumobotics"},"audio":{"format":"pcm","codec":"raw","rate":16000,"bits":16,"channel":1},"request":{"model_name":"bigmodel","enable_itn":true,"enable_punc":true,"enable_nonstream":true,"result_type":"full"}}"#;
    let frame = pack_frame(MSG_FULL_CLIENT, 0, SERIAL_JSON, COMPRESS_NONE, payload);
    client
        .send(FrameType::Binary(false), &frame)
        .map_err(|e| format!("send full request: {e}"))
}

fn send_audio(
    client: &mut EspWebSocketClient<'_>,
    pcm: &[i16],
    last: bool,
    payload: &mut Vec<u8>,
    frame: &mut Vec<u8>,
) -> Result<(), String> {
    payload.clear();
    payload.reserve(pcm.len() * 2);
    for sample in pcm {
        payload.extend_from_slice(&sample.to_le_bytes());
    }
    let flags = if last { FLAG_LAST_NO_SEQ } else { 0 };
    pack_frame_into(frame, MSG_AUDIO_ONLY, flags, 0, COMPRESS_NONE, payload);
    client
        .send(FrameType::Binary(false), frame)
        .map_err(|e| format!("send audio: {e}"))
}

fn pack_frame(msg_type: u8, flags: u8, serial: u8, compress: u8, payload: &[u8]) -> Vec<u8> {
    let mut frame = Vec::new();
    pack_frame_into(&mut frame, msg_type, flags, serial, compress, payload);
    frame
}

fn pack_frame_into(
    frame: &mut Vec<u8>,
    msg_type: u8,
    flags: u8,
    serial: u8,
    compress: u8,
    payload: &[u8],
) {
    frame.clear();
    frame.reserve(8 + payload.len());
    frame.push(0x11);
    frame.push((msg_type << 4) | flags);
    frame.push((serial << 4) | compress);
    frame.push(0x00);
    frame.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    frame.extend_from_slice(payload);
}

#[derive(Eq, PartialEq)]
enum RecvState {
    Continue,
    Last,
    Closed,
}

fn drain_results(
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

fn recv_result(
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
    crate::cloud::serial::print_progress(&text);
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

fn request_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!(
        "{:08x}-{:04x}-4{:03x}-8{:03x}-{:012x}",
        (nanos >> 96) as u32,
        (nanos >> 80) as u16,
        (nanos >> 68) as u16 & 0x0fff,
        (nanos >> 56) as u16 & 0x0fff,
        nanos as u64 & 0xffff_ffff_ffff
    )
}
