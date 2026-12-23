//! 模型没有先写原文或没有 speak 时，要求补全后再播报。

pub const MAX_NUDGES: u32 = 3;

pub const CONTINUE_PROMPT: &str = "\
刚才已经写出要播报的原文，但没有 speak。不要重复那段原文，直接调用 speak，把同一段话写成对应语言的假名。假名按语句连续书写，不要用顿号把每个字隔开。";

pub const TEXT_FIRST_PROMPT: &str = "\
刚才调用了 speak，但没有先写出要播报的原文。请先在助手正文输出要说的完整内容，再调用 speak，koe 必须对应这段原文。";
