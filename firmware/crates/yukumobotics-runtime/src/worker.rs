//! 对话工作线程。主循环只投递文本、收取结果。

use std::sync::mpsc::{self, Receiver, SyncSender};

use esp_idf_svc::sys::{MALLOC_CAP_8BIT, MALLOC_CAP_SPIRAM};

use super::dialog::Dialog;
use super::dispatcher::SharedLed;
use crate::{context, tuning::agent};
use yukumobotics_platform::thread::{self as fw_thread, ThreadConfig};

enum DialogJob {
    Reply { text: String, led: SharedLed },
    Clear,
}

pub struct DialogWorker {
    jobs: SyncSender<DialogJob>,
    done: Receiver<Result<String, String>>,
}

impl DialogWorker {
    pub fn start(mut dialog: Dialog) -> Result<Self, String> {
        let (jobs, job_rx) = mpsc::sync_channel::<DialogJob>(1);
        let (done_tx, done) = mpsc::channel::<Result<String, String>>();
        fw_thread::spawn(
            ThreadConfig::new("dialog", agent::DIALOG_STACK)
                .with_stack_caps(MALLOC_CAP_SPIRAM | MALLOC_CAP_8BIT),
            move || {
                while let Ok(job) = job_rx.recv() {
                    match job {
                        DialogJob::Reply { text, mut led } => {
                            let result = dialog.reply(&text, &mut led);
                            if done_tx.send(result).is_err() {
                                break;
                            }
                        }
                        DialogJob::Clear => {
                            dialog.clear_history();
                            context::finish(None);
                        }
                    }
                }
            },
        )?;
        context::finish(None);
        Ok(Self { jobs, done })
    }

    pub fn submit(&self, text: String, led: SharedLed) -> Result<(), String> {
        self.jobs
            .try_send(DialogJob::Reply { text, led })
            .map_err(|_| "dialog worker stopped".to_string())
    }

    pub fn clear(&self) -> Result<(), String> {
        self.jobs
            .try_send(DialogJob::Clear)
            .map_err(|_| "dialog worker stopped".to_string())
    }

    pub fn try_recv(&self) -> Option<Result<String, String>> {
        self.done.try_recv().ok()
    }
}
