//! 豆包 ASR 帧打包与发送。

use std::time::{SystemTime, UNIX_EPOCH};

use esp_idf_svc::ws::client::{EspWebSocketClient, FrameType};

pub(crate) const MSG_FULL_CLIENT: u8 = 0b0001;
pub(crate) const MSG_AUDIO_ONLY: u8 = 0b0010;
pub(crate) const MSG_FULL_SERVER: u8 = 0b1001;
pub(crate) const MSG_ERROR: u8 = 0b1111;
pub(crate) const FLAG_LAST_NO_SEQ: u8 = 0b0010;
pub(crate) const FLAG_LAST_NEG_SEQ: u8 = 0b0011;
pub(crate) const SERIAL_JSON: u8 = 0b0001;
pub(crate) const COMPRESS_NONE: u8 = 0b0000;

pub(crate) fn send_full_request(client: &mut EspWebSocketClient<'_>) -> Result<(), String> {
    let payload = br#"{"user":{"uid":"yukumobotics"},"audio":{"format":"pcm","codec":"raw","rate":16000,"bits":16,"channel":1},"request":{"model_name":"bigmodel","enable_itn":true,"enable_punc":true,"enable_nonstream":true,"result_type":"full"}}"#;
    let frame = pack_frame(MSG_FULL_CLIENT, 0, SERIAL_JSON, COMPRESS_NONE, payload);
    client
        .send(FrameType::Binary(false), &frame)
        .map_err(|e| format!("send full request: {e}"))
}

pub(crate) fn send_audio(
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

pub(crate) fn request_id() -> String {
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
