//! LD017 雷达触发器。短句由本模块声明，runtime 决定何时播报。

use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};

use yukumobotics_core::{Event, ModuleDecl, ModuleRole, PromptTemplate, Trigger};

pub const RADAR_KOE: PromptTemplate = PromptTemplate {
    id: "radar_koe",
    text: "ン？。",
};

pub const DECL: ModuleDecl = ModuleDecl::new("ld017", ModuleRole::Trigger)
    .with_sections(&["feedback"])
    .with_prompts(&[RADAR_KOE]);

#[derive(Clone, Copy, Debug)]
pub struct RadarSample {
    pub source: u8,
    pub present: bool,
}

pub struct Ld017Trigger {
    rx: Receiver<RadarSample>,
}

impl Ld017Trigger {
    pub fn channel() -> (Sender<RadarSample>, Self) {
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
            Ok(sample) => Some(Event::Radar {
                source: sample.source,
                present: sample.present,
            }),
            Err(TryRecvError::Empty | TryRecvError::Disconnected) => None,
        }
    }
}
