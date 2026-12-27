//! 对话、识别和合成的窄接口。输入输出不同，不合并成万能调用。

use super::cancel::CancelToken;
use super::chat::{ChatEvent, ToolSpec};
use super::message::Message;

pub trait LlmProvider: Send {
    fn stream_chat(
        &mut self,
        messages: &[Message],
        tools: &[ToolSpec],
        cancel: &CancelToken,
        emit: &mut dyn FnMut(ChatEvent),
    ) -> Result<(), String>;
}

pub trait AsrProvider: Send {
    fn transcribe_pcm(&mut self, pcm: &[i16], cancel: &CancelToken) -> Result<String, String>;
}

pub trait TtsProvider: Send {
    fn synthesize(&mut self, input: &str, cancel: &CancelToken) -> Result<Vec<i16>, String>;
}
