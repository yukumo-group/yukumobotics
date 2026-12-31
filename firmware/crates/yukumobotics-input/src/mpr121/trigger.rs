//! MPR121 触摸触发器。短句由本模块声明，runtime 决定何时播报。

use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};

use yukumobotics_core::{Event, ModuleDecl, ModuleRole, PromptTemplate, Trigger};

pub const TOUCH_KOE: PromptTemplate = PromptTemplate {
    id: "touch_koe",
    text: "ンー'。",
};

pub const DECL: ModuleDecl = ModuleDecl::new("mpr121", ModuleRole::Trigger)
    .with_sections(&["feedback"])
    .with_prompts(&[TOUCH_KOE]);

pub struct Mpr121Trigger {
    rx: Receiver<u8>,
}

impl Mpr121Trigger {
    pub fn channel() -> (Sender<u8>, Self) {
        let (tx, rx) = mpsc::channel();
        (tx, Self { rx })
    }

    pub fn idle() -> Self {
        Self::channel().1
    }
}

impl Trigger for Mpr121Trigger {
    fn decl(&self) -> ModuleDecl {
        DECL
    }

    fn poll(&mut self) -> Option<Event> {
        match self.rx.try_recv() {
            Ok(channel) => Some(Event::Touch { channel }),
            Err(TryRecvError::Empty | TryRecvError::Disconnected) => None,
        }
    }
}
