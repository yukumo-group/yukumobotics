//! 按名称、栈、核和优先级启动 ESP-IDF pthread。

use std::ffi::CString;
use std::thread;

use esp_idf_svc::sys::{esp_pthread_get_default_config, esp_pthread_set_cfg};

pub struct ThreadConfig {
    pub name: &'static str,
    pub stack: usize,
    pub core: Option<i32>,
    pub prio: Option<usize>,
    pub stack_caps: Option<u32>,
}

impl ThreadConfig {
    pub const fn new(name: &'static str, stack: usize) -> Self {
        Self {
            name,
            stack,
            core: None,
            prio: None,
            stack_caps: None,
        }
    }

    pub const fn with_core(mut self, core: i32) -> Self {
        self.core = Some(core);
        self
    }

    pub const fn with_prio(mut self, prio: usize) -> Self {
        self.prio = Some(prio);
        self
    }

    pub const fn with_stack_caps(mut self, caps: u32) -> Self {
        self.stack_caps = Some(caps);
        self
    }
}

pub fn spawn<F>(cfg: ThreadConfig, work: F) -> Result<(), String>
where
    F: FnOnce() + Send + 'static,
{
    spawn_joinable(cfg, work).map(|_| ())
}

pub fn spawn_joinable<F, T>(cfg: ThreadConfig, work: F) -> Result<thread::JoinHandle<T>, String>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    let thread_name = CString::new(cfg.name).map_err(|err| format!("{} name: {err}", cfg.name))?;
    unsafe {
        let mut pthread = esp_pthread_get_default_config();
        pthread.thread_name = thread_name.as_ptr();
        pthread.stack_size = cfg.stack;
        pthread.inherit_cfg = false;
        if let Some(core) = cfg.core {
            pthread.pin_to_core = core;
        }
        if let Some(prio) = cfg.prio {
            pthread.prio = prio;
        }
        if let Some(caps) = cfg.stack_caps {
            pthread.stack_alloc_caps = caps;
        }
        let rc = esp_pthread_set_cfg(&pthread);
        if rc != 0 {
            return Err(format!("{} pthread cfg: {rc}", cfg.name));
        }
    }
    let spawned = thread::Builder::new()
        .name(cfg.name.into())
        .stack_size(cfg.stack)
        .spawn(work)
        .map_err(|err| format!("{} thread: {err}", cfg.name));
    unsafe {
        let pthread = esp_pthread_get_default_config();
        let _ = esp_pthread_set_cfg(&pthread);
    }
    spawned
}
