//! LD017 雷达触发器。第一期只注册，runtime 默认忽略雷达事件。

use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};

use yukumobotics_core::{Event, ModuleDecl, ModuleRole, Trigger};

pub const DECL: ModuleDecl = ModuleDecl::new("ld017", ModuleRole::Trigger);

pub struct Ld017Trigger {
    rx: Receiver<bool>,
}

impl Ld017Trigger {
    pub fn channel() -> (Sender<bool>, Self) {
        let (tx, rx) = mpsc::channel();
        (tx, Self { rx })
    }

    pub fn idle() -> Self {
        Self::channel().1
    }
}

impl Trigger for Ld017Trigger {
    fn decl(&self) -> ModuleDecl {
        DECL
    }

    fn poll(&mut self) -> Option<Event> {
        match self.rx.try_recv() {
            Ok(present) => Some(Event::Radar { present }),
            Err(TryRecvError::Empty | TryRecvError::Disconnected) => None,
        }
    }
}
