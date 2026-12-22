//! 构建时从 `.env` 写入 flash 的编译期常量。不要在日志里打印密钥。

pub const VOICE_API_KEY: &str = env!("VOICE_API_KEY");
pub const DEEPSEEK_API_KEY: &str = env!("DEEPSEEK_API_KEY");
pub const WIFI_SSID: &str = env!("WIFI_SSID");
pub const WIFI_PASS: &str = env!("WIFI_PASS");
pub const AQTK10_DEV_KEY: &str = env!("AQTK10_DEV_KEY");

pub fn require_runtime_secrets() {
    assert!(
        !WIFI_SSID.is_empty(),
        "WIFI_SSID missing: copy firmware/.env.example to firmware/.env and rebuild"
    );
    assert!(
        !VOICE_API_KEY.is_empty(),
        "VOICE_API_KEY missing: set the Doubao Voice API key in firmware/.env and rebuild"
    );
    assert!(
        !DEEPSEEK_API_KEY.is_empty(),
        "DEEPSEEK_API_KEY missing: set the DeepSeek API key in firmware/.env and rebuild"
    );
}
