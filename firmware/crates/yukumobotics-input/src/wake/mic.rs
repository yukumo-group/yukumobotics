//! 麦克风唤醒触发器。采集和模型仍由装配根喂入，本模块只把命中收成事件。

use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};

use yukumobotics_core::{Event, ModuleDecl, ModuleRole, Trigger};

pub const DECL: ModuleDecl =
    ModuleDecl::new("wake-mic", ModuleRole::Trigger).with_sections(&["wake", "utterance"]);

#[derive(Clone, Copy, Debug)]
pub enum MicNotice {
    Wake,
    Utterance,
}

pub struct WakeMicTrigger {
    rx: Receiver<MicNotice>,
}

impl WakeMicTrigger {
    pub fn channel() -> (Sender<MicNotice>, Self) {
        let (tx, rx) = mpsc::channel();
        (tx, Self { rx })
    }
}

impl Trigger for WakeMicTrigger {
    fn decl(&self) -> ModuleDecl {
        DECL
    }

    fn poll(&mut self) -> Option<Event> {
        match self.rx.try_recv() {
            Ok(MicNotice::Wake) => Some(Event::WakeDetected),
            Ok(MicNotice::Utterance) => Some(Event::UtteranceReady),
            Err(TryRecvError::Empty | TryRecvError::Disconnected) => None,
        }
    }
}
