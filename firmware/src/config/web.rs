//! 局域网配置页。浏览器 GET 页面，GET/PUT `/api/config` 读写 JSON。

use esp_idf_svc::http::Method;
use esp_idf_svc::http::server::{Configuration, EspHttpServer};
use esp_idf_svc::io::Write;
use log::info;
use serde::{Deserialize, Serialize};

use super::defaults::RuntimeConfig;
use super::runtime;
use super::web_page::PAGE;
use crate::cloud::secrets::{self, SecretsForm};
use crate::cloud::wifi_switch;
use crate::tts::aqtk10;

#[derive(Serialize, Deserialize)]
struct WebConfig {
    #[serde(flatten)]
    runtime: RuntimeConfig,
    #[serde(default)]
    secrets: SecretsForm,
}

pub fn start() -> Result<(), String> {
    let port = runtime::snapshot().web_port;
    let conf = Configuration {
        http_port: port,
        stack_size: 16384,
        max_uri_handlers: 8,
        lru_purge_enable: true,
        uri_match_wildcard: false,
        ..Default::default()
    };
    let mut server = EspHttpServer::new(&conf).map_err(|err| format!("http server: {err}"))?;
    server
        .fn_handler("/", Method::Get, |request| {
            request
                .into_response(
                    200,
                    Some("OK"),
                    &[("Content-Type", "text/html; charset=utf-8")],
                )?
                .write_all(PAGE.as_bytes())?;
            Ok::<(), esp_idf_svc::io::EspIOError>(())
        })
        .map_err(|err| format!("http /: {err}"))?;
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
    super::web_context::attach(&mut server)?;
    std::mem::forget(server);
    info!("config web: http://<ip>:{port}/");
    Ok(())
}

fn current_web() -> WebConfig {
    WebConfig {
        runtime: runtime::snapshot(),
        secrets: secrets::snapshot().public_form(),
    }
}

fn apply_json(body: &[u8]) -> Result<String, String> {
    let next: WebConfig = serde_json::from_slice(body).map_err(|err| format!("json: {err}"))?;
    super::validate::check(&next.runtime)?;
    let live = runtime::snapshot();
    let reboot_needed = live.pins != next.runtime.pins || live.devices != next.runtime.devices;
    let old_secrets = secrets::snapshot();
    let merged = old_secrets.merge_form(&next.secrets)?;
    let wifi_changed = old_secrets.wifi_changed(&merged);
    if wifi_changed {
        secrets::replace_ram(merged.clone());
        if let Err(err) = wifi_switch::reconnect() {
            secrets::replace_ram(old_secrets);
            wifi_switch::reconnect_or_warn();
            return Err(format!("wifi connect failed, rolled back: {err}"));
        }
    }
    if let Err(err) = secrets::persist(merged) {
        if wifi_changed {
            secrets::replace_ram(old_secrets);
            wifi_switch::reconnect_or_warn();
        }
        return Err(err);
    }
    runtime::replace(next.runtime)?;
    aqtk10::apply_dev_key_now();
    if reboot_needed {
        Ok("已保存，针脚和硬件开关需重启".into())
    } else {
        Ok("已保存".into())
    }
}
