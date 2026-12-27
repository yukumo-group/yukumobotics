//! 触发器送入 runtime 的事件。载荷保持小，PCM 等大缓冲由会话侧持有。

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Event {
    WakeDetected,
    UtteranceReady,
    BootPressed,
    Touch { channel: u8 },
    Radar { source: u8, present: bool },
    Cancel,
}
