//! 豆包 V3 HTTP 单向流式合成。响应是连续 JSON，音频字段为 Base64 PCM。

use std::time::Duration;

use esp_idf_svc::http::Method;
use esp_idf_svc::http::client::{Configuration as HttpConfiguration, EspHttpConnection};
use log::info;
use serde_json::{Value, json};
use yukumobotics_config::snapshot;
use yukumobotics_core::CancelToken;

use crate::b64;

pub fn synthesize_pcm(text: &str, cancel: &CancelToken) -> Result<Vec<i16>, String> {
    cancel.check()?;
    let key = crate::api_key();
    if key.is_empty() {
        return Err("VOICE_API_KEY missing".into());
    }
    let cfg = snapshot();
    let body = json!({
        "user": { "uid": "yukumobotics" },
        "req_params": {
            "text": text,
            "speaker": cfg.tts.speaker,
            "audio_params": {
                "format": "pcm",
                "sample_rate": yukumobotics_config::audio::SAMPLE_RATE
            }
        }
    });
    let payload = serde_json::to_vec(&body).map_err(|err| format!("tts json: {err}"))?;
    let request_id = request_id();
    let headers = [
        ("Content-Type", "application/json"),
        ("X-Api-Key", key.as_str()),
        ("X-Api-Resource-Id", cfg.tts.resource_id.as_str()),
        ("X-Api-Request-Id", request_id.as_str()),
    ];
    info!("tts: synthesize {} bytes", text.len());
    let mut client = post(&cfg.tts.url, &headers, &payload, cfg.tts.timeout_ms)?;
    let raw = read_all(&mut client, cfg.tts.max_response_bytes)?;
    cancel.check()?;
    decode_stream(&raw)
}

fn post(
    url: &str,
    headers: &[(&str, &str)],
    body: &[u8],
    timeout_ms: u32,
) -> Result<EspHttpConnection, String> {
    let config = HttpConfiguration {
        timeout: Some(Duration::from_millis(timeout_ms as u64)),
        buffer_size: Some(4096),
        crt_bundle_attach: Some(esp_idf_svc::sys::esp_crt_bundle_attach),
        ..Default::default()
    };
    let mut client = EspHttpConnection::new(&config).map_err(|e| format!("http client: {e}"))?;
    client
        .initiate_request(Method::Post, url, headers)
        .map_err(|e| format!("initiate request: {e}"))?;
    client
        .write_all(body)
        .map_err(|e| format!("write body: {e}"))?;
    client
        .initiate_response()
        .map_err(|e| format!("initiate response: {e}"))?;
    Ok(client)
}

fn read_all(client: &mut EspHttpConnection, limit: usize) -> Result<Vec<u8>, String> {
    let mut body = Vec::new();
    let mut buf = [0u8; 512];
    loop {
        let n = client
            .read(&mut buf)
            .map_err(|e| format!("read body: {e}"))?;
        if n == 0 {
            break;
        }
        if body.len() + n > limit {
            return Err("tts response too large".into());
        }
        body.extend_from_slice(&buf[..n]);
    }
    Ok(body)
}

fn decode_stream(raw: &[u8]) -> Result<Vec<i16>, String> {
    let text = String::from_utf8_lossy(raw);
    let mut pcm = Vec::new();
    let stream = serde_json::Deserializer::from_str(&text).into_iter::<Value>();
    let mut saw_end = false;
    for item in stream {
        let value = item.map_err(|err| format!("tts json: {err}"))?;
        let code = value.get("code").and_then(Value::as_i64).unwrap_or(-1);
        if code == 20_000_000 {
            saw_end = true;
            continue;
        }
        if code != 0 {
            let message = value
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("tts error");
            return Err(format!("tts {code}: {message}"));
        }
        if let Some(data) = value.get("data").and_then(Value::as_str)
            && !data.is_empty()
        {
            let bytes = b64::decode(data)?;
            if bytes.len() % 2 != 0 {
                return Err("tts pcm align".into());
            }
            pcm.extend(
                bytes
                    .chunks_exact(2)
                    .map(|pair| i16::from_le_bytes([pair[0], pair[1]])),
            );
        }
    }
    if pcm.is_empty() {
        return Err(if saw_end {
            "tts empty audio".into()
        } else {
            "tts missing audio".into()
        });
    }
    Ok(pcm)
}

fn request_id() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{nanos:x}")
}
