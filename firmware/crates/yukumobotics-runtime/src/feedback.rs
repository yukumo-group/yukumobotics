//! 触摸和雷达的默认反馈。只决定灯色和保持时间，不打断对话轮次。

use std::time::{Duration, Instant};

use yukumobotics_config::snapshot;
use yukumobotics_core::Event;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FeedbackKind {
    Touch,
    Radar,
}

#[derive(Clone, Debug)]
pub struct Feedback {
    pub kind: FeedbackKind,
    pub color: [u8; 3],
    pub hold: Duration,
}

pub struct FeedbackPolicy {
    last_touch: Option<Instant>,
    last_radar: Option<Instant>,
}

impl FeedbackPolicy {
    pub fn new() -> Self {
        Self {
            last_touch: None,
            last_radar: None,
        }
    }

    pub fn react(&mut self, event: &Event) -> Option<Feedback> {
        let cfg = snapshot().feedback;
        let cooldown = Duration::from_millis(cfg.cooldown_ms as u64);
        let hold = Duration::from_millis(cfg.hold_ms as u64);
        match event {
            Event::Touch { .. } => {
                if cooled(self.last_touch, cooldown) {
                    self.last_touch = Some(Instant::now());
                    Some(Feedback {
                        kind: FeedbackKind::Touch,
                        color: cfg.touch,
                        hold,
                    })
                } else {
                    None
                }
            }
            Event::Radar { present: true, .. } => {
                if cooled(self.last_radar, cooldown) {
                    self.last_radar = Some(Instant::now());
                    Some(Feedback {
                        kind: FeedbackKind::Radar,
                        color: cfg.radar,
                        hold,
                    })
                } else {
                    None
                }
            }
            Event::Radar { present: false, .. }
            | Event::WakeDetected
            | Event::UtteranceReady
            | Event::BootPressed
            | Event::Cancel => None,
        }
    }
}

impl Default for FeedbackPolicy {
    fn default() -> Self {
        Self::new()
    }
}

fn cooled(last: Option<Instant>, cooldown: Duration) -> bool {
    last.is_none_or(|at| at.elapsed() >= cooldown)
}
