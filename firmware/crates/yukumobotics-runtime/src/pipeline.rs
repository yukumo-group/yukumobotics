//! 轮询已注册触发器。触摸和雷达事件在第一期丢弃，不改变反馈。

use log::info;
use yukumobotics_core::{Event, Trigger};

pub struct Pipeline {
    triggers: Vec<Box<dyn Trigger>>,
}

impl Pipeline {
    pub fn new() -> Self {
        Self {
            triggers: Vec::new(),
        }
    }

    pub fn register(&mut self, trigger: Box<dyn Trigger>) {
        let decl = trigger.decl();
        info!("runtime: register trigger {}", decl.id);
        self.triggers.push(trigger);
    }

    pub fn poll(&mut self) -> Vec<Event> {
        let mut events = Vec::new();
        for trigger in &mut self.triggers {
            while let Some(event) = trigger.poll() {
                events.push(event);
            }
        }
        events
    }

    /// 第一期只记录并丢弃触摸/雷达；语音和 BOOT 仍走现有主循环。
    pub fn accept_phase_a(&mut self) {
        for event in self.poll() {
            match event {
                Event::Touch { channel } => {
                    info!("runtime: ignore touch channel {channel}");
                }
                Event::Radar { present } => {
                    info!("runtime: ignore radar present={present}");
                }
                Event::WakeDetected
                | Event::UtteranceReady
                | Event::BootPressed
                | Event::Cancel => {}
            }
        }
    }
}

impl Default for Pipeline {
    fn default() -> Self {
        Self::new()
    }
}
