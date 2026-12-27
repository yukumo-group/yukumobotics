//! 触发器只产事件，不驱动执行器，也不调用 Provider。

use super::decl::ModuleDecl;
use super::event::Event;

pub trait Trigger: Send {
    fn decl(&self) -> ModuleDecl;
    fn poll(&mut self) -> Option<Event>;
}
