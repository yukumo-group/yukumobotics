//! 模型没有 speak 时，要求改用 speak 向用户传达信息。

pub const MAX_NUDGES: u32 = 3;

pub const CONTINUE_PROMPT: &str = "\
用户看不到纯文本。刚才没有 speak。请立刻用 speak 说出要传达的内容。假名按语句连续书写，不要用顿号把每个字隔开。";
