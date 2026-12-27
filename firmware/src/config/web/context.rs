//! 查看和清空当前对话上下文。

use esp_idf_svc::http::Method;
use esp_idf_svc::http::server::EspHttpServer;
use esp_idf_svc::io::Write;

use yukumobotics_runtime::context;

pub fn attach(server: &mut EspHttpServer<'_>) -> Result<(), String> {
    server
        .fn_handler("/api/context", Method::Get, |request| {
            let body = serde_json::to_vec(&context::snapshot()).unwrap_or_else(|_| b"[]".to_vec());
            request
                .into_response(
                    200,
                    Some("OK"),
                    &[("Content-Type", "application/json; charset=utf-8")],
                )?
                .write_all(&body)?;
            Ok::<(), esp_idf_svc::io::EspIOError>(())
        })
        .map_err(|err| format!("http get context: {err}"))?;
    server
        .fn_handler("/api/context", Method::Post, |request| {
            context::request_clear();
            request
                .into_response(
                    200,
                    Some("OK"),
                    &[("Content-Type", "text/plain; charset=utf-8")],
                )?
                .write_all("已请求清空".as_bytes())?;
            Ok::<(), esp_idf_svc::io::EspIOError>(())
        })
        .map_err(|err| format!("http post context: {err}"))?;
    Ok(())
}
