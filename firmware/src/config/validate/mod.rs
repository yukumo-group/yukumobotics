//! 运行时配置的范围和舵机列表校验。

use crate::config::prompts::{MAX_PROMPT, MAX_TOOL_PROMPT};
use crate::config::schema::{AppConfig, ServoAxis};

mod pins;

pub const MAX_SERVOS: usize = 16;
pub const MAX_AXIS_NAME: usize = 32;
pub const MAX_AXIS_DESC: usize = 96;

pub fn check(cfg: &AppConfig) -> Result<(), String> {
    if cfg.servos.len() > MAX_SERVOS {
        return Err("too many servos".into());
    }
    if cfg.web_port == 0 {
        return Err("web_port must be 1-65535".into());
    }
    pins::check(&cfg.pins, &cfg.devices)?;
    check_prompts(cfg)?;
    if cfg.deepseek.model.trim().is_empty() {
        return Err("model empty".into());
    }
    cfg.hardware.validate()?;
    if cfg.speech.vol > yukumobotics_board::safety::MAX_VOLUME {
        return Err("vol out of range".into());
    }
    if cfg.tts.backend != "aqtk" && cfg.tts.backend != "doubao" {
        return Err("tts.backend must be aqtk or doubao".into());
    }
    if cfg.tts.url.trim().is_empty() || cfg.tts.speaker.trim().is_empty() {
        return Err("tts url or speaker empty".into());
    }
    let mut names = std::collections::BTreeSet::new();
    let mut channels = std::collections::BTreeSet::new();
    for axis in &cfg.servos {
        check_axis(axis)?;
        if !names.insert(axis.name.clone()) {
            return Err(format!("duplicate axis {}", axis.name));
        }
        if !channels.insert(axis.channel) {
            return Err(format!("duplicate channel {}", axis.channel));
        }
    }
    Ok(())
}

fn check_prompts(cfg: &AppConfig) -> Result<(), String> {
    if cfg.prompts.role.trim().is_empty() || cfg.prompts.role.len() > MAX_PROMPT {
        return Err("role prompt length".into());
    }
    if cfg.prompts.speak.trim().is_empty() || cfg.prompts.speak.len() > MAX_PROMPT {
        return Err("speak prompt length".into());
    }
    for (name, text) in [
        ("set_led", cfg.prompts.set_led.as_str()),
        ("pose", cfg.prompts.pose.as_str()),
        ("animation", cfg.prompts.animation.as_str()),
    ] {
        if text.len() > MAX_TOOL_PROMPT
            || (text.trim().is_empty() && !crate::config::prompts::factory(name).is_empty())
        {
            return Err(format!("{name} prompt length"));
        }
    }
    Ok(())
}

fn check_axis(axis: &ServoAxis) -> Result<(), String> {
    if axis.channel > 15 {
        return Err("channel must be 0-15".into());
    }
    if axis.name.is_empty() || axis.name.len() > MAX_AXIS_NAME {
        return Err("axis name length".into());
    }
    if !axis
        .name
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
    {
        return Err(format!("axis name {}", axis.name));
    }
    if axis.description.len() > MAX_AXIS_DESC {
        return Err("axis description too long".into());
    }
    if !yukumobotics_board::safety::valid_limits(axis.min_us, axis.mid_us, axis.max_us) {
        return Err(format!("{} requires min < mid < max us", axis.name));
    }
    Ok(())
}
