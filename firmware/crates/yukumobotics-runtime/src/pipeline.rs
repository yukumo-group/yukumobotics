//! 轮询已注册触发器。语音轮次和 BOOT 取消仍由应用包现有 dispatcher 执行。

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
}

impl Default for Pipeline {
    fn default() -> Self {
        Self::new()
    }
}
