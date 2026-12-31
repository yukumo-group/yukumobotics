//! 运行时配置里较长的缺省值构造。

use super::defaults::{AgentRuntime, LedRuntime, SpeechRuntime};
use crate::config::{agent, led, speech};

pub fn agent_defaults() -> AgentRuntime {
    AgentRuntime {
        max_turns: agent::MAX_TURNS,
        max_history_bytes: agent::MAX_HISTORY_BYTES,
        max_message_bytes: agent::MAX_MESSAGE_BYTES,
        max_system_bytes: agent::MAX_SYSTEM_BYTES,
        max_tool_calls: agent::MAX_TOOL_CALLS,
        max_speak_rounds: agent::MAX_SPEAK_ROUNDS,
        turn_timeout_ms: agent::TURN_TIMEOUT_MS,
        max_arg_bytes: agent::MAX_ARG_BYTES,
        max_result_bytes: agent::MAX_RESULT_BYTES,
        self_check: agent::SELF_CHECK,
        follow_up: agent::FOLLOW_UP,
        boot_debounce_ms: agent::BOOT_DEBOUNCE_MS,
    }
}

pub fn speech_defaults() -> SpeechRuntime {
    SpeechRuntime {
        max_koe_bytes: speech::MAX_KOE_BYTES,
        max_speak_arg_bytes: speech::MAX_SPEAK_ARG_BYTES,
        drain_timeout_ms: speech::DRAIN_TIMEOUT_MS,
        dma_drain_ms: speech::DMA_DRAIN_MS,
        vol: speech::VOL,
        sentence_pause_ms: speech::SENTENCE_PAUSE_MS,
    }
}

pub fn led_defaults() -> LedRuntime {
    LedRuntime {
        boot: led::BOOT,
        idle: led::IDLE,
        wake: led::WAKE,
        busy: led::BUSY,
        error: led::ERROR,
        warn: led::WARN,
        boot_breathe_period_ms: led::BOOT_BREATHE_PERIOD_MS,
        listen_breathe_period_ms: led::LISTEN_BREATHE_PERIOD_MS,
        breathe_step_ms: led::BREATHE_STEP_MS,
        breathe_min: led::BREATHE_MIN,
        breathe_max: led::BREATHE_MAX,
        error_hold_ms: led::ERROR_HOLD_MS,
    }
}
