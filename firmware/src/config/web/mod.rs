//! 局域网网页。`/` 是小车主页面，`/config` 是配置页，`/setup` 是配网页。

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
use yukumobotics_tts::aqtk as aqtk10;

use page::PAGE;

mod context;
mod page;

const SETUP_PAGE: &str = include_str!("setup.html");

#[derive(Serialize, Deserialize)]
struct WebConfig {
    #[serde(skip_deserializing)]
    battery_startup_mv: Option<u32>,
    #[serde(flatten)]
    runtime: AppConfig,
    #[serde(default)]
    secrets: SecretsForm,
}

pub fn start() -> Result<(), String> {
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
        .fn_handler("/", Method::Get, |request| {
            let body = if provision::portal_active() {
                SETUP_PAGE
            } else {
                cart_page()
            };
            html(request, body)
        })
        .map_err(|err| format!("http /: {err}"))?;
    server
        .fn_handler("/setup", Method::Get, |request| html(request, SETUP_PAGE))
        .map_err(|err| format!("http /setup: {err}"))?;
    #[cfg(esp_idf_bt_nimble_enabled)]
    crate::cart::attach(&mut server)?;
    attach_wifi_api(&mut server)?;
    server
        .fn_handler("/config", Method::Get, |request| html(request, PAGE))
        .map_err(|err| format!("http /config: {err}"))?;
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
                        .write_all("已恢复出厂默认，舵机、针脚和硬件开关需重启生效".as_bytes())?;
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
        .fn_handler("/*", Method::Get, |request| {
            if provision::portal_active() {
                redirect_setup(request)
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

fn cart_page() -> &'static str {
    #[cfg(esp_idf_bt_nimble_enabled)]
    {
        crate::cart::CART_PAGE
    }
    #[cfg(not(esp_idf_bt_nimble_enabled))]
    {
        PAGE
    }
}

fn html(
    request: Request<&mut esp_idf_svc::http::server::EspHttpConnection<'_>>,
    body: &str,
) -> Result<(), EspIOError> {
    request
        .into_response(
            200,
            Some("OK"),
            &[("Content-Type", "text/html; charset=utf-8")],
        )?
        .write_all(body.as_bytes())?;
    Ok(())
}

fn redirect_setup(
    request: Request<&mut esp_idf_svc::http::server::EspHttpConnection<'_>>,
) -> Result<(), EspIOError> {
    let ip = wifi_switch::ap_ip().unwrap_or_else(|| "192.168.4.1".into());
    let location = format!("http://{ip}/setup");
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
        secrets: secrets::snapshot().public_form(),
    }
}

fn apply_json(body: &[u8]) -> Result<String, String> {
    let next: WebConfig = serde_json::from_slice(body).map_err(|err| format!("json: {err}"))?;
    crate::config::validate::check(&next.runtime)?;
    let live = runtime::snapshot();
    let reboot_needed = live.servos != next.runtime.servos
        || live.pins != next.runtime.pins
        || live.devices != next.runtime.devices;
    let old_secrets = secrets::snapshot();
    let merged = old_secrets.merge_form(&next.secrets)?;
    let wifi_changed = old_secrets.wifi_changed(&merged);
    if wifi_changed {
        secrets::replace_ram(merged.clone());
        crate::config::publish_provider_keys();
        if let Err(err) = wifi_switch::reconnect() {
            secrets::replace_ram(old_secrets);
            crate::config::publish_provider_keys();
            wifi_switch::reconnect_or_warn();
            return Err(format!("wifi connect failed, rolled back: {err}"));
        }
    }
    if let Err(err) = secrets::persist(merged) {
        if wifi_changed {
            secrets::replace_ram(old_secrets);
            crate::config::publish_provider_keys();
            wifi_switch::reconnect_or_warn();
        }
        return Err(err);
    }
    crate::config::publish_provider_keys();
    runtime::replace(next.runtime)?;
    aqtk10::apply_dev_key_now();
    if reboot_needed {
        Ok("已保存，针脚、硬件开关和舵机参数需重启生效".into())
    } else {
        Ok("已保存".into())
    }
}
