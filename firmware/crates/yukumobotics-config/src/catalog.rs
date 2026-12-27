//! 收集各模块声明，供默认配置和网页分组使用。

use std::sync::{Mutex, OnceLock};

use yukumobotics_core::ModuleDecl;

static DECLS: OnceLock<Mutex<Vec<ModuleDecl>>> = OnceLock::new();

pub fn register_modules(decls: &[ModuleDecl]) {
    let slot = DECLS.get_or_init(|| Mutex::new(Vec::new()));
    if let Ok(mut current) = slot.lock() {
        current.clear();
        current.extend_from_slice(decls);
    }
}

pub fn module_decls() -> Vec<ModuleDecl> {
    DECLS
        .get()
        .and_then(|lock| lock.lock().ok().map(|decls| decls.clone()))
        .unwrap_or_default()
}
