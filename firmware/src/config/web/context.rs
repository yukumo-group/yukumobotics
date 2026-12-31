//! 局域网对话。WebSocket 只通知更新；文本和快照仍通过同源 HTTP 传输。

use esp_idf_svc::http::Method;
use esp_idf_svc::http::server::{EspHttpServer, ws::EspHttpWsDetachedSender};
use esp_idf_svc::io::{EspIOError, Write};
use esp_idf_svc::ws::FrameType;
use std::sync::{Arc, Mutex, mpsc};
use yukumobotics_cloud::provision;
use yukumobotics_platform::thread::{self, ThreadConfig};
use yukumobotics_runtime::context;

#[derive(serde::Deserialize)]
struct Message {
    text: String,
}

pub fn attach(server: &mut EspHttpServer<'_>) -> Result<(), String> {
    for path in ["/api/context", "/api/context/live"] {
        server
            .fn_handler(path, Method::Get, move |request| {
                // Do not expose transcripts on the open provisioning AP.
                let (status, body) = if provision::portal_active() {
                    (403, "请先关闭配网热点".as_bytes().to_vec())
                } else {
                    let data = if path == "/api/context" {
                        serde_json::to_vec(&context::snapshot())
                    } else {
                        serde_json::to_vec(&context::live())
                    };
                    match data {
                        Ok(bytes) => (200, bytes),
                        Err(_) => (500, b"cannot encode conversation".to_vec()),
                    }
                };
                let mime = if status == 200 {
                    "application/json; charset=utf-8"
                } else {
                    "text/plain; charset=utf-8"
                };
                request
                    .into_response(
                        status,
                        None,
                        &[("Content-Type", mime), ("Cache-Control", "no-store")],
                    )?
                    .write_all(&body)?;
                Ok::<(), EspIOError>(())
            })
            .map_err(|err| format!("http get {path}: {err}"))?;
    }
    for path in ["/api/context", "/api/context/send"] {
        server
            .fn_handler(path, Method::Post, move |mut request| {
                let (status, message) = if provision::portal_active() {
                    (403, "请先关闭配网热点")
                } else if path == "/api/context" {
                    match context::request_clear() {
                        Ok(()) => (202, "已请求清空"),
                        Err(err) => (409, err),
                    }
                } else if request.header("X-Yukumo-Action") != Some("confirmed") {
                    (403, "请从设备对话页发送")
                } else {
                    let body = super::read_body(&mut request, 8192)?;
                    match serde_json::from_slice::<Message>(&body) {
                        Ok(input) if !input.text.trim().is_empty() => {
                            match context::send(&input.text) {
                                Ok(()) => (202, "已接收"),
                                Err(err) => (409, err),
                            }
                        }
                        _ => (400, "消息为空、过长或格式无效"),
                    }
                };
                request
                    .into_response(
                        status,
                        None,
                        &[("Content-Type", "text/plain; charset=utf-8")],
                    )?
                    .write_all(message.as_bytes())?;
                Ok::<(), EspIOError>(())
            })
            .map_err(|err| format!("http post {path}: {err}"))?;
    }
    // Failure to allocate a notification task must not take down provisioning.
    if let Err(err) = attach_updates(server) {
        log::warn!("context updates: {err}; using HTTP polling");
    }
    Ok(())
}

fn attach_updates(server: &mut EspHttpServer<'_>) -> Result<(), String> {
    let clients = Arc::new(Mutex::new(Vec::<EspHttpWsDetachedSender>::new()));
    let sockets = clients.clone();
    let (tx, rx) = mpsc::sync_channel(1);
    thread::spawn(ThreadConfig::new("chat-events", 4096), move || {
        while rx.recv().is_ok() {
            // Sending queues work on the HTTP task. Never hold the sessions
            // mutex while waiting for it (close handlers also need that lock).
            let targets = clients.lock().unwrap().clone();
            if targets.is_empty() {
                continue;
            }
            for mut target in targets {
                if !target.is_closed() {
                    let _ = target.send(FrameType::Text(false), b"changed");
                }
            }
            // Coalesce frequent partial transcripts on the single HTTP task.
            std::thread::sleep(std::time::Duration::from_millis(150));
        }
    })?;
    server
        .ws_handler("/api/context/events", None, move |socket| {
            if socket.is_closed() {
                sockets
                    .lock()
                    .unwrap()
                    .retain(|s| s.session() != socket.session());
            } else if socket.is_new() {
                let sender = socket.create_detached_sender()?;
                sockets.lock().unwrap().push(sender);
            } else {
                // This channel is server-to-client only.
                socket.recv(&mut [0; 32])?;
            }
            Ok::<(), esp_idf_svc::sys::EspError>(())
        })
        .map_err(|err| err.to_string())?;

    context::subscribe(tx);
    Ok(())
}
