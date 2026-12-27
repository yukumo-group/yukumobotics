//! MPR121 触摸触发器。第一期只注册，runtime 默认忽略触摸事件。

use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};

use yukumobotics_core::{Event, ModuleDecl, ModuleRole, Trigger};

pub const DECL: ModuleDecl = ModuleDecl::new("mpr121", ModuleRole::Trigger);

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
