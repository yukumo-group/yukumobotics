//! 对话工作线程。主循环只投递文本、收取结果。

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

use esp_idf_svc::sys::{MALLOC_CAP_8BIT, MALLOC_CAP_SPIRAM};

use super::dialog::Dialog;
use super::dispatcher::SharedLed;
use yukumobotics_config::agent;
use yukumobotics_platform::thread::{self as fw_thread, ThreadConfig};

struct DialogJob {
    text: String,
    led: SharedLed,
}

pub struct DialogWorker {
    jobs: Sender<DialogJob>,
    done: Receiver<Result<String, String>>,
}

impl DialogWorker {
    pub fn start(mut dialog: Dialog) -> Result<Self, String> {
        let (jobs, job_rx) = mpsc::channel::<DialogJob>();
        let (done_tx, done) = mpsc::channel::<Result<String, String>>();
        fw_thread::spawn(
            ThreadConfig::new("dialog", agent::DIALOG_STACK)
                .with_stack_caps(MALLOC_CAP_SPIRAM | MALLOC_CAP_8BIT),
            move || {
                loop {
                    if crate::context::take_clear() {
                        dialog.clear_history();
                    }
                    match job_rx.recv_timeout(Duration::from_millis(200)) {
                        Ok(job) => {
                            let mut led = job.led;
                            let result = dialog.reply(&job.text, &mut led);
                            if done_tx.send(result).is_err() {
                                break;
                            }
                        }
                        Err(RecvTimeoutError::Timeout) => {}
                        Err(RecvTimeoutError::Disconnected) => break,
                    }
                }
            },
        )?;
        Ok(Self { jobs, done })
    }

    pub fn submit(&self, text: String, led: SharedLed) -> Result<(), String> {
        self.jobs
            .send(DialogJob { text, led })
            .map_err(|_| "dialog worker stopped".to_string())
    }

    pub fn try_recv(&self) -> Option<Result<String, String>> {
        self.done.try_recv().ok()
    }
}
