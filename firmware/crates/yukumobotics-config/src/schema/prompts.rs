//! 角色提示和各工具 prompt。出厂文本在这里，网页可改，下一轮对话生效。

use serde::{Deserialize, Serialize};

pub const ROLE: &str = "你是fumo。";

pub const SPEAK: &str = "\
向用户播报。用户听不到纯文本，每轮必须先在助手正文写出要播报的完整原文，再调用本工具。\
原文用要说的那种语言书写：中文就写汉字，朗读诗词也先写出原诗。不要只交 speak。\
用户听不到这段原文，喇叭只播 koe。原文用来固定要说的话，并留在对话历史里。\
koe 必须对应刚才写出的原文，不能另写一套，必须是对应语言的音译假名，不能写汉字、拼音或英文单词。fumo→フモ。\
只能用音声記号列読み記号表里的音。不要写シィ，写シ或シー。\
中文按普通话写假名，英语按英语发音写假名，日语才按日语写。\
假名按语句连续书写。顿号只放在较长的自然停顿，不要每个字或每个词后面都加顿号。\
中英日都要标重音：半角 ' 写在该音节最后一个假名后。ニー'，不要ニ'ー。拗音写成じゅ'。\
示例：先写「你好。」再 speak ニーハオ'。我在听→ウォー'ザイティン。hello→ハロー'。こんにちは。\
可用假名和 、。？ 及 ' / ; + ,。不要用 ・。句末用。或？。超长 koe 本地会拆块，不要一句一次调用。\
本轮要说的话一次 speak 完。工具返回已播报后结束本轮，不要重复自我介绍或重说同一件事。\
用户说继续时，根据历史里上次写出的原文，从没念完的地方接着写原文并 speak。没听清就先写「我在听。」再 speak：ウォー'ザイティン。";

pub const SPEAK_TEXT: &str = "\
向用户播报。用户听不到纯文本，每轮必须先在助手正文写出要播报的完整原文，再调用本工具。\
text 用要说的那种语言书写：中文就写汉字，朗读诗词也先写出原诗。不要只交 speak。\
用户听不到这段原文，喇叭只播 text。原文用来固定要说的话，并留在对话历史里。\
text 必须对应刚才写出的原文，不能另写一套。\
本轮要说的话一次 speak 完。工具返回已播报后结束本轮，不要重复自我介绍或重说同一件事。\
用户说继续时，根据历史里上次写出的原文，从没念完的地方接着写原文并 speak。没听清就先写「我在听。」再 speak。";

pub const SET_LED: &str =
    "设置板载 RGB 灯颜色。仅在用户明确要求改灯时调用。参数为 r、g、b，范围 0 到 255。";
pub const POSE: &str = "设置一个或多个舵机的当前姿态。需要摆姿势时调用。axes 里每项是轴名称和脉宽 µs。轴名必须是配置里的 unique 名称。";
pub const ANIMATION: &str = "播放一段姿势动画。需要连续动作时调用。keyframes 每项包含时间 t_ms、轴名称 axis 和脉宽 us。t_ms 从动画开始计，单位毫秒。";

pub const MAX_PROMPT: usize = 4096;
pub const MAX_TOOL_PROMPT: usize = 1024;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PromptsRuntime {
    #[serde(default = "default_role")]
    pub role: String,
    #[serde(default = "default_speak")]
    pub speak: String,
    #[serde(default = "default_set_led")]
    pub set_led: String,
    #[serde(default = "default_pose")]
    pub pose: String,
    #[serde(default = "default_animation")]
    pub animation: String,
    #[serde(default, skip_serializing)]
    pub context: String,
}

pub fn defaults() -> PromptsRuntime {
    PromptsRuntime {
        role: ROLE.to_string(),
        speak: SPEAK.to_string(),
        set_led: SET_LED.to_string(),
        pose: POSE.to_string(),
        animation: ANIMATION.to_string(),
        context: String::new(),
    }
}

pub fn normalize(prompts: &mut PromptsRuntime, legacy_prompt: &str) {
    if prompts.role.trim().is_empty() {
        prompts.role = if is_legacy_mixed(legacy_prompt) {
            ROLE.to_string()
        } else if !legacy_prompt.trim().is_empty() {
            legacy_prompt.to_string()
        } else {
            ROLE.to_string()
        };
    }
    if prompts.speak.trim().is_empty() {
        prompts.speak = SPEAK.to_string();
    } else if !prompts.context.trim().is_empty() && !prompts.speak.contains("用户听不到纯文本")
    {
        let merged = format!("{}\n{}", prompts.speak.trim(), prompts.context.trim());
        if merged.len() <= MAX_PROMPT {
            prompts.speak = merged;
        }
    }
    if prompts.set_led.trim().is_empty() {
        prompts.set_led = SET_LED.to_string();
    }
    if prompts.pose.trim().is_empty() {
        prompts.pose = POSE.to_string();
    }
    if prompts.animation.trim().is_empty() {
        prompts.animation = ANIMATION.to_string();
    }
    prompts.context.clear();
}

fn is_legacy_mixed(prompt: &str) -> bool {
    prompt.contains("再调用 speak") || prompt.contains("调用 set_led")
}

fn default_role() -> String {
    ROLE.to_string()
}
fn default_speak() -> String {
    SPEAK.to_string()
}
fn default_set_led() -> String {
    SET_LED.to_string()
}
fn default_pose() -> String {
    POSE.to_string()
}
fn default_animation() -> String {
    ANIMATION.to_string()
}
