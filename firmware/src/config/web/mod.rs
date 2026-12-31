//! 局域网网页。`/` 是小车主页面，`/config` 是配置页，`/setup` 是配网页。

use std::sync::OnceLock;
use std::time::Duration;

use esp_idf_svc::http::Method;
use esp_idf_svc::http::server::{Configuration, EspHttpServer, Request};
use esp_idf_svc::io::{EspIOError, Write};
use log::info;
use serde::{Deserialize, Serialize};

use crate::config::runtime;
use crate::config::schema::AppConfig;
use yukumobotics_cloud::provision;
use yukumobotics_cloud::secrets::{self, SecretsForm};
use yukumobotics_cloud::wifi_switch;
use yukumobotics_output::ServoHandle;
use yukumobotics_tts::aqtk as aqtk10;

mod context;

#[derive(Serialize, Deserialize)]
struct WebConfig {
    #[serde(skip_deserializing)]
    battery_startup_mv: Option<u32>,
    #[serde(flatten)]
    runtime: AppConfig,
    #[serde(default)]
    secrets: SecretsForm,
}

pub fn start(servo: &'static OnceLock<ServoHandle>) -> Result<(), String> {
    let port = runtime::snapshot().web_port;
    let conf = Configuration {
        http_port: port,
        stack_size: 12288,
        max_sessions: 8,
        max_open_sockets: 7,
        session_timeout: Duration::from_secs(120),
        max_uri_handlers: 32,
        lru_purge_enable: true,
        uri_match_wildcard: true,
        ..Default::default()
    };
    let mut server = EspHttpServer::new(&conf).map_err(|err| format!("http server: {err}"))?;
    server
        .fn_handler("/", Method::Get, move |request| {
            if provision::portal_active() {
                redirect_setup(request, port)
            } else {
                html(request)
            }
        })
        .map_err(|err| format!("http /: {err}"))?;
    for path in ["/setup", "/config", "/context"] {
        server
            .fn_handler(path, Method::Get, html)
            .map_err(|err| format!("http {path}: {err}"))?;
    }
    for (path, mime, bytes) in [
        (
            "/app.js",
            "text/javascript; charset=utf-8",
            include_bytes!(concat!(env!("OUT_DIR"), "/web/app.js.gz")).as_slice(),
        ),
        (
            "/app.css",
            "text/css; charset=utf-8",
            include_bytes!(concat!(env!("OUT_DIR"), "/web/app.css.gz")).as_slice(),
        ),
    ] {
        server
            .fn_handler(path, Method::Get, move |request| {
                request
                    .into_response(
                        200,
                        Some("OK"),
                        &[
                            ("Content-Type", mime),
                            ("Content-Encoding", "gzip"),
                            ("Cache-Control", "no-cache"),
                        ],
                    )?
                    .write_all(bytes)?;
                Ok::<(), EspIOError>(())
            })
            .map_err(|err| format!("http {path}: {err}"))?;
    }
    server
        .fn_handler("/api/config/schema", Method::Get, |request| {
            request
                .into_response(
                    200,
                    Some("OK"),
                    &[("Content-Type", "application/json; charset=utf-8")],
                )?
                .write_all(include_bytes!(concat!(env!("OUT_DIR"), "/web_schema.json")))?;
            Ok::<(), EspIOError>(())
        })
        .map_err(|err| format!("http get schema: {err}"))?;
    #[cfg(esp_idf_bt_nimble_enabled)]
    crate::cart::attach(&mut server)?;
    attach_wifi_api(&mut server)?;
    server
        .fn_handler("/api/servos/center", Method::Post, move |request| {
            // Require a same-origin UI request, not a cross-site HTML form.
            if request.header("X-Yukumo-Action") != Some("confirmed") {
                request
                    .into_response(403, Some("Forbidden"), &[])?
                    .write_all(b"confirmation required")?;
                return Ok(());
            }
            let config = runtime::snapshot();
            let result = if provision::portal_active() {
                Err("请先关闭配网热点".to_string())
            } else if !config.devices.enabled("pca9685") || config.servos.is_empty() {
                Err("舵机未启用或未配置".to_string())
            } else if let Some(handle) = servo.get() {
                handle.center(config.servos)
            } else {
                Err("舵机尚未就绪".to_string())
            };
            let (status, message) = match result {
                Ok(()) => (202, "已发送回中指令".to_string()),
                Err(err) => (409, err),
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
        .map_err(|err| format!("http center servos: {err}"))?;
    server
        .fn_handler("/api/modules", Method::Get, |request| {
            let body = serde_json::to_vec(&crate::config::module_decls())
                .unwrap_or_else(|_| b"[]".to_vec());
            request
                .into_response(
                    200,
                    Some("OK"),
                    &[("Content-Type", "application/json; charset=utf-8")],
                )?
                .write_all(&body)?;
            Ok::<(), esp_idf_svc::io::EspIOError>(())
        })
        .map_err(|err| format!("http get modules: {err}"))?;
    server
        .fn_handler("/api/hardware", Method::Get, |request| {
            request
                .into_response(
                    200,
                    Some("OK"),
                    &[("Content-Type", "application/json; charset=utf-8")],
                )?
                .write_all(crate::config::gpio_cfg::HARDWARE_JSON)?;
            Ok::<(), esp_idf_svc::io::EspIOError>(())
        })
        .map_err(|err| format!("http get hardware: {err}"))?;
    server
        .fn_handler("/api/config", Method::Get, |request| {
            let body = serde_json::to_vec(&current_web()).unwrap_or_else(|_| b"{}".to_vec());
            request
                .into_response(
                    200,
                    Some("OK"),
                    &[("Content-Type", "application/json; charset=utf-8")],
                )?
                .write_all(&body)?;
            Ok::<(), esp_idf_svc::io::EspIOError>(())
        })
        .map_err(|err| format!("http get config: {err}"))?;
    server
        .fn_handler("/api/config", Method::Put, |mut request| {
            let mut body = Vec::new();
            let mut buf = [0u8; 512];
            loop {
                let n = request.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                if body.len().saturating_add(n) > 16384 {
                    request
                        .into_response(413, Some("Payload Too Large"), &[])?
                        .write_all(b"config too large")?;
                    return Ok(());
                }
                body.extend_from_slice(&buf[..n]);
            }
            match apply_json(&body) {
                Ok(message) => {
                    request
                        .into_response(
                            200,
                            Some("OK"),
                            &[("Content-Type", "text/plain; charset=utf-8")],
                        )?
                        .write_all(message.as_bytes())?;
                }
                Err(err) => {
                    request
                        .into_response(400, Some("Bad Request"), &[("Content-Type", "text/plain")])?
                        .write_all(err.as_bytes())?;
                }
            }
            Ok::<(), esp_idf_svc::io::EspIOError>(())
        })
        .map_err(|err| format!("http put config: {err}"))?;
    server
        .fn_handler("/api/config/reset", Method::Post, |request| {
            match runtime::reset_defaults() {
                Ok(()) => {
                    request
                        .into_response(
                            200,
                            Some("OK"),
                            &[("Content-Type", "text/plain; charset=utf-8")],
                        )?
                        .write_all("已恢复默认，重启设备后全部生效".as_bytes())?;
                }
                Err(err) => {
                    request
                        .into_response(400, Some("Bad Request"), &[("Content-Type", "text/plain")])?
                        .write_all(err.as_bytes())?;
                }
            }
            Ok::<(), esp_idf_svc::io::EspIOError>(())
        })
        .map_err(|err| format!("http reset config: {err}"))?;
    context::attach(&mut server)?;
    server
        .fn_handler("/*", Method::Get, move |request| {
            if provision::portal_active() {
                redirect_setup(request, port)
            } else {
                request
                    .into_response(404, Some("Not Found"), &[])?
                    .write_all(b"not found")?;
                Ok(())
            }
        })
        .map_err(|err| format!("http /*: {err}"))?;
    std::mem::forget(server);
    info!("web: http://<ip>:{port}/ cart, http://<ip>:{port}/config, http://<ip>:{port}/setup");
    Ok(())
}

fn html(
    request: Request<&mut esp_idf_svc::http::server::EspHttpConnection<'_>>,
) -> Result<(), EspIOError> {
    request
        .into_response(
            200,
            Some("OK"),
            &[
                ("Content-Type", "text/html; charset=utf-8"),
                ("Cache-Control", "no-cache"),
            ],
        )?
        .write_all(include_bytes!(concat!(env!("OUT_DIR"), "/web/index.html")))?;
    Ok(())
}

fn redirect_setup(
    request: Request<&mut esp_idf_svc::http::server::EspHttpConnection<'_>>,
    port: u16,
) -> Result<(), EspIOError> {
    let ip = wifi_switch::ap_ip().unwrap_or_else(|| "192.168.4.1".into());
    let location = format!("http://{ip}:{port}/setup");
    request
        .into_response(
            302,
            Some("Found"),
            &[
                ("Location", location.as_str()),
                ("Content-Type", "text/plain; charset=utf-8"),
            ],
        )?
        .write_all(b"Redirect to the captive portal")?;
    Ok(())
}

fn attach_wifi_api(server: &mut EspHttpServer<'_>) -> Result<(), String> {
    server
        .fn_handler("/api/wifi/status", Method::Get, |request| {
            let body =
                serde_json::to_vec(&provision::snapshot()).unwrap_or_else(|_| b"{}".to_vec());
            request
                .into_response(
                    200,
                    Some("OK"),
                    &[("Content-Type", "application/json; charset=utf-8")],
                )?
                .write_all(&body)?;
            Ok::<(), EspIOError>(())
        })
        .map_err(|err| format!("http /api/wifi/status: {err}"))?;
    server
        .fn_handler("/api/wifi/portal", Method::Post, |request| {
            provision::request_portal();
            request
                .into_response(200, Some("OK"), &[("Content-Type", "text/plain")])?
                .write_all(b"starting")?;
            Ok::<(), EspIOError>(())
        })
        .map_err(|err| format!("http /api/wifi/portal: {err}"))?;
    server
        .fn_handler("/api/wifi/scan", Method::Get, |request| {
            match provision::scan() {
                Ok(list) => {
                    let body = serde_json::to_vec(&list).unwrap_or_else(|_| b"[]".to_vec());
                    request
                        .into_response(
                            200,
                            Some("OK"),
                            &[("Content-Type", "application/json; charset=utf-8")],
                        )?
                        .write_all(&body)?;
                }
                Err(err) => {
                    request
                        .into_response(500, Some("Error"), &[("Content-Type", "text/plain")])?
                        .write_all(err.as_bytes())?;
                }
            }
            Ok::<(), EspIOError>(())
        })
        .map_err(|err| format!("http /api/wifi/scan: {err}"))?;
    server
        .fn_handler("/api/wifi/provision", Method::Post, |mut request| {
            let body = read_body(&mut request, 512)?;
            match serde_json::from_slice::<ProvisionForm>(&body)
                .map_err(|err| format!("json: {err}"))
                .and_then(|form| provision::submit(&form.ssid, &form.pass))
            {
                Ok(()) => {
                    request
                        .into_response(200, Some("OK"), &[("Content-Type", "text/plain")])?
                        .write_all(b"connecting")?;
                }
                Err(err) => {
                    request
                        .into_response(400, Some("Bad Request"), &[("Content-Type", "text/plain")])?
                        .write_all(err.as_bytes())?;
                }
            }
            Ok::<(), EspIOError>(())
        })
        .map_err(|err| format!("http /api/wifi/provision: {err}"))?;
    server
        .fn_handler("/api/wifi/provision/done", Method::Post, |request| {
            provision::request_close();
            request
                .into_response(200, Some("OK"), &[("Content-Type", "text/plain")])?
                .write_all(b"closing")?;
            Ok::<(), EspIOError>(())
        })
        .map_err(|err| format!("http /api/wifi/provision/done: {err}"))?;
    Ok(())
}

#[derive(Deserialize)]
struct ProvisionForm {
    ssid: String,
    #[serde(default)]
    pass: String,
}

fn read_body(
    request: &mut Request<&mut esp_idf_svc::http::server::EspHttpConnection<'_>>,
    max: usize,
) -> Result<Vec<u8>, EspIOError> {
    let mut body = Vec::new();
    let mut buf = [0u8; 256];
    loop {
        let n = request.read(&mut buf)?;
        if n == 0 {
            break;
        }
        if body.len().saturating_add(n) > max {
            body.clear();
            break;
        }
        body.extend_from_slice(&buf[..n]);
    }
    Ok(body)
}

fn current_web() -> WebConfig {
    WebConfig {
        battery_startup_mv: yukumobotics_input::battery_voltage::startup_mv(),
        runtime: runtime::snapshot(),
        secrets: SecretsForm::default(),
    }
}

fn apply_json(body: &[u8]) -> Result<String, String> {
    let next: WebConfig = serde_json::from_slice(body).map_err(|err| format!("json: {err}"))?;
    crate::config::validate::check(&next.runtime)?;
    let live = runtime::snapshot();
    let reboot_needed = live.servos != next.runtime.servos
        || live.pins != next.runtime.pins
        || live.web_port != next.runtime.web_port
        || live.devices != next.runtime.devices;
    if next.secrets != SecretsForm::default() {
        secrets::persist(secrets::snapshot().merge_form(&next.secrets)?)?;
        crate::config::publish_provider_keys();
        aqtk10::apply_dev_key_now();
    }
    runtime::replace(next.runtime)?;
    if reboot_needed {
        Ok("已保存，重启设备后生效".into())
    } else {
        Ok("已保存".into())
    }
}
