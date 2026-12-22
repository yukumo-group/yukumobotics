//! 串口输出适配器。云端客户端本身不打印。

use std::io::{self, Write};

pub fn print_progress(text: &str) {
    if text.is_empty() {
        return;
    }
    println!("{text}");
    let _ = io::stdout().flush();
}

pub fn print_final(label: &str, text: &str) {
    if text.is_empty() {
        return;
    }
    println!("{label}: {text}");
    let _ = io::stdout().flush();
}
