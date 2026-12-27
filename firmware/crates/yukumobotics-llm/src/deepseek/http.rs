//! 共用 HTTP POST 与错误体读取。

use std::time::Duration;

use esp_idf_svc::http::Method;
use esp_idf_svc::http::client::{Configuration as HttpConfiguration, EspHttpConnection};

pub struct HttpPost<'a> {
    pub url: &'a str,
    pub headers: &'a [(&'a str, &'a str)],
    pub body: &'a [u8],
    pub timeout_ms: u32,
    pub buffer_size: usize,
}

pub fn post(req: HttpPost<'_>) -> Result<EspHttpConnection, String> {
    let config = HttpConfiguration {
        timeout: Some(Duration::from_millis(req.timeout_ms as u64)),
        buffer_size: Some(req.buffer_size),
        crt_bundle_attach: Some(esp_idf_svc::sys::esp_crt_bundle_attach),
        ..Default::default()
    };
    let mut client = EspHttpConnection::new(&config).map_err(|e| format!("http client: {e}"))?;
    client
        .initiate_request(Method::Post, req.url, req.headers)
        .map_err(|e| format!("initiate request: {e}"))?;
    client
        .write_all(req.body)
        .map_err(|e| format!("write body: {e}"))?;
    client
        .initiate_response()
        .map_err(|e| format!("initiate response: {e}"))?;
    Ok(client)
}

pub fn read_all(client: &mut EspHttpConnection, limit: usize) -> Result<Vec<u8>, String> {
    let mut body = Vec::new();
    let mut buf = [0u8; 512];
    loop {
        let n = client
            .read(&mut buf)
            .map_err(|e| format!("read body: {e}"))?;
        if n == 0 {
            break;
        }
        if body.len() < limit {
            let take = (limit - body.len()).min(n);
            body.extend_from_slice(&buf[..take]);
        }
    }
    Ok(body)
}

pub fn read_text(client: &mut EspHttpConnection, limit: usize) -> Result<String, String> {
    let body = read_all(client, limit)?;
    Ok(String::from_utf8_lossy(&body).into_owned())
}
