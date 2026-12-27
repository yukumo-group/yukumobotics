//! 启动和对话后的堆、栈余量日志。只记录，不据此改配置。

use std::ffi::CString;

use esp_idf_svc::sys::{
    MALLOC_CAP_INTERNAL, MALLOC_CAP_SPIRAM, TaskHandle_t, heap_caps_get_free_size,
    heap_caps_get_largest_free_block, heap_caps_get_minimum_free_size, uxTaskGetStackHighWaterMark,
    xTaskGetCurrentTaskHandle, xTaskGetHandle,
};
use log::info;

use yukumobotics_config::{agent, asr, capture, speech};

const NAMED_STACKS: &[(&str, usize)] = &[
    ("mic-capture", capture::STACK),
    ("speech-play", speech::PLAY_STACK as usize),
    ("speech-synth", speech::SYNTH_STACK as usize),
    ("dialog", agent::DIALOG_STACK),
    ("asr-stream", asr::CONNECT_THREAD_STACK),
    ("boot-irq", 4096),
    ("ws2812", 4096),
];

pub fn log_heap(tag: &str) {
    let internal_free = unsafe { heap_caps_get_free_size(MALLOC_CAP_INTERNAL) };
    let internal_min = unsafe { heap_caps_get_minimum_free_size(MALLOC_CAP_INTERNAL) };
    let internal_largest = unsafe { heap_caps_get_largest_free_block(MALLOC_CAP_INTERNAL) };
    let spiram_free = unsafe { heap_caps_get_free_size(MALLOC_CAP_SPIRAM) };
    let spiram_min = unsafe { heap_caps_get_minimum_free_size(MALLOC_CAP_SPIRAM) };
    let spiram_largest = unsafe { heap_caps_get_largest_free_block(MALLOC_CAP_SPIRAM) };
    info!(
        "heap {tag}: internal free={internal_free} min={internal_min} largest={internal_largest}; spiram free={spiram_free} min={spiram_min} largest={spiram_largest}"
    );
}

pub fn log_stacks(tag: &str) {
    log_current_stack(tag, "main", 20480);
    for &(name, configured) in NAMED_STACKS {
        log_named_stack(tag, name, configured);
    }
}

fn log_current_stack(tag: &str, name: &str, configured: usize) {
    let handle = unsafe { xTaskGetCurrentTaskHandle() };
    log_stack_handle(tag, name, configured, handle);
}

fn log_named_stack(tag: &str, name: &str, configured: usize) {
    let Ok(cname) = CString::new(name) else {
        return;
    };
    let handle = unsafe { xTaskGetHandle(cname.as_ptr()) };
    if handle.is_null() {
        return;
    }
    log_stack_handle(tag, name, configured, handle);
}

fn log_stack_handle(tag: &str, name: &str, configured: usize, handle: TaskHandle_t) {
    // ESP-IDF 把 StackType_t 定义成 u8，high water mark 的单位已经是字节。
    let unused = unsafe { uxTaskGetStackHighWaterMark(handle) } as usize;
    info!(
        "stack {tag} {name}: unused={unused} used={} of {configured}",
        configured.saturating_sub(unused)
    );
}
