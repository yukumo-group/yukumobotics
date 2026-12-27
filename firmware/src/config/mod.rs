//! 应用侧配置入口。结构、NVS 和校验在 `yukumobotics-config`，网页留在本模块。

mod web;

pub use web::start as start_web;
pub use yukumobotics_config::*;

pub fn register_factory_modules() {
    register_modules(&[
        yukumobotics_input::wake_mic::DECL,
        yukumobotics_input::boot_trigger::DECL,
        yukumobotics_input::mpr121_trigger::DECL,
        yukumobotics_input::ld017_trigger::DECL,
        yukumobotics_output::led::DECL,
        yukumobotics_output::speech::DECL,
        yukumobotics_output::servo::DECL,
        yukumobotics_llm::DECL,
        yukumobotics_asr::DECL,
        yukumobotics_tts::aqtk::DECL,
        yukumobotics_tts::doubao::DECL,
    ]);
}
