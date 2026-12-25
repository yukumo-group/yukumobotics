//! 小车主页面和 `/api/cart`。

use esp_idf_svc::http::Method;
use esp_idf_svc::http::server::EspHttpServer;
use esp_idf_svc::io::Write;

use super::page::PAGE;

pub fn attach(server: &mut EspHttpServer<'_>) -> Result<(), String> {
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
        .fn_handler("/api/cart", Method::Get, |request| {
            let body = serde_json::to_vec(&super::snapshot()).unwrap_or_else(|_| b"{}".to_vec());
            request
                .into_response(
                    200,
                    Some("OK"),
                    &[("Content-Type", "application/json; charset=utf-8")],
                )?
                .write_all(&body)?;
            Ok::<(), esp_idf_svc::io::EspIOError>(())
        })
        .map_err(|err| format!("http get cart: {err}"))?;
    server
        .fn_handler("/api/cart", Method::Post, |mut request| {
            let mut body = Vec::new();
            let mut buf = [0u8; 256];
            loop {
                let n = request.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                if body.len().saturating_add(n) > 512 {
                    request
                        .into_response(413, Some("Payload Too Large"), &[])?
                        .write_all(b"cart command too large")?;
                    return Ok(());
                }
                body.extend_from_slice(&buf[..n]);
            }
            let parsed: Result<serde_json::Value, _> = serde_json::from_slice(&body);
            match parsed
                .map_err(|err| format!("json: {err}"))
                .and_then(|value| dispatch_cart(&value))
            {
                Ok(line) => {
                    request
                        .into_response(
                            200,
                            Some("OK"),
                            &[("Content-Type", "text/plain; charset=utf-8")],
                        )?
                        .write_all(line.as_bytes())?;
                }
                Err(err) => {
                    request
                        .into_response(400, Some("Bad Request"), &[("Content-Type", "text/plain")])?
                        .write_all(err.as_bytes())?;
                }
            }
            Ok::<(), esp_idf_svc::io::EspIOError>(())
        })
        .map_err(|err| format!("http post cart: {err}"))?;
    Ok(())
}

fn dispatch_cart(value: &serde_json::Value) -> Result<String, String> {
    let cmd = value
        .get("cmd")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "missing cmd".to_string())?
        .trim()
        .to_ascii_uppercase();
    if cmd == "CONNECT" {
        super::request_connect()?;
        return Ok("CONNECT".into());
    }
    let line = super::format_command(value)?;
    super::send_line(&line)?;
    Ok(line)
}
