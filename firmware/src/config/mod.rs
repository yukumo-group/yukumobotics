//! 应用侧配置入口。本模块拥有整机配置、硬件装配清单与校验。

mod web;

pub use web::start as start_web;
include!(concat!(env!("OUT_DIR"), "/config_gen.rs"));
pub mod pins {
    include!(concat!(env!("OUT_DIR"), "/board_pins.rs"));
}
mod catalog;
pub mod runtime;
pub mod schema;
pub mod validate;
pub use catalog::{module_decls, register_modules};
pub use runtime::snapshot;
pub use schema::{AppConfig, ServoAxis, devices_cfg, gpio_cfg, prompts};

pub fn register_factory_modules() {
    let mut modules = Vec::from(include!(concat!(env!("OUT_DIR"), "/hardware_modules.rs")));
    modules.extend([
        yukumobotics_llm::DECL,
        yukumobotics_asr::DECL,
        yukumobotics_tts::aqtk::DECL,
        yukumobotics_tts::doubao::DECL,
    ]);
    register_modules(&modules);
}

pub fn publish_provider_keys() {
    let secrets = yukumobotics_cloud::secrets::snapshot();
    yukumobotics_llm::set_api_key(secrets.deepseek_api_key);
    yukumobotics_asr::set_api_key(secrets.voice_api_key.clone());
    yukumobotics_tts::set_dev_key(secrets.aqtk10_dev_key);
    yukumobotics_tts::set_api_key(secrets.voice_api_key);
}
