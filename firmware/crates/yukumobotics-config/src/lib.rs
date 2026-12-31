//! Typed NVS storage and read-only configuration views.
pub mod store;

use std::sync::OnceLock;

/// The application supplies a projection from its current configuration at startup.
pub struct View<T>(OnceLock<fn() -> T>);
impl<T> View<T> {
    pub const fn new() -> Self {
        Self(OnceLock::new())
    }
    pub fn bind(&self, read: fn() -> T) {
        self.0.set(read).expect("settings already bound");
    }
    pub fn get(&self) -> T {
        self.0.get().expect("settings not bound")()
    }
}
