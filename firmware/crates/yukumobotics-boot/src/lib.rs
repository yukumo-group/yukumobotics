//! BOOT 触发器。按下后只产 `BootPressed`，取消逻辑由 runtime 处理。

use std::sync::mpsc::{self, Receiver, TryRecvError};

use esp_idf_svc::hal::gpio::{Input, PinDriver};
use yukumobotics_core::{Event, ModuleDecl, ModuleRole, Trigger};

pub const DECL: ModuleDecl = ModuleDecl::new("boot", ModuleRole::Trigger);

pub struct BootTrigger {
    rx: Receiver<()>,
}

impl BootTrigger {
    pub fn spawn(pin: PinDriver<'static, Input>) -> Result<Self, String> {
        let (tx, rx) = mpsc::channel();
        yukumobotics_board::boot::spawn_watch(pin, move || {
            let _ = tx.send(());
        })?;
        Ok(Self { rx })
    }
}

impl Trigger for BootTrigger {
    fn decl(&self) -> ModuleDecl {
        DECL
    }

    fn poll(&mut self) -> Option<Event> {
        match self.rx.try_recv() {
            Ok(()) => Some(Event::BootPressed),
            Err(TryRecvError::Empty | TryRecvError::Disconnected) => None,
        }
    }
}
