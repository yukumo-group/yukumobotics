//! AquesTalk10 合成速度与资源占用：cargo run --release --bin aqtk10_bench
//! 只测合成，不播放。串口打印 init、逐句耗时、RTF、堆和栈余量。
//! 后半段用长短句、复杂音素和异常输入压栈。

use std::thread;
use std::time::Instant;

use esp_idf_svc::sys::{
    MALLOC_CAP_INTERNAL, MALLOC_CAP_SPIRAM, heap_caps_get_free_size,
    heap_caps_get_largest_free_block, heap_caps_get_minimum_free_size, heap_caps_get_total_size,
    uxTaskGetStackHighWaterMark, xTaskGetCurrentTaskHandle,
};
use log::{error, info};
use yukumobotics::config::demo;
use yukumobotics_tts::aqtk::{self as aqtk10, Aqtk10Voice};

const PHRASES: &[&str] = &[
    "あ",
    "こんにちは",
    "ゆっくりしていってね",
    "きょうはいいてんきですね。これはごうせいそくどのそくていです。",
];

struct StressCase {
    name: &'static str,
    koe: &'static str,
}

const STRESS: &[StressCase] = &[
    StressCase {
        name: "short",
        koe: "あ",
    },
    StressCase {
        name: "accent-pause",
        koe: "これわ、おんせーき'ごーです。",
    },
    StressCase {
        name: "youon-sokuon",
        koe: "じゅ'んび、できたよ。がっこうへ/いって、きっぷを/かう。",
    },
    StressCase {
        name: "unvoiced-nasal",
        koe: "え'るめ_スの/あ'_クせさりー。めだかの/カ゜っこーわ、かわの+な'か。",
    },
    StressCase {
        name: "question-tags",
        koe: "でんわば'んごーわ、<NUM VAL=01-2345-6789>です。きの'ーわ、<NUMK VAL=321162567>+でした。ろくおん+しま'すか？",
    },
    StressCase {
        name: "phrase-breaks",
        koe: "あ'くせんと;な'どの/かなめとな'る、ふぁいるお/ほぞん、",
    },
    StressCase {
        name: "empty",
        koe: "",
    },
    StressCase {
        name: "ascii",
        koe: "hello world 123",
    },
    StressCase {
        name: "kanji",
        koe: "今日は良い天気ですね",
    },
    StressCase {
        name: "invalid-symbols",
        koe: "xyz!!!@@@",
    },
    StressCase {
        name: "bad-accent",
        koe: "じ'ゅんび、できたよ。",
    },
    StressCase {
        name: "double-accent",
        koe: "ひと'つのあくせんと'くです。",
    },
    StressCase {
        name: "unclosed-tag",
        koe: "<NUM VAL=123",
    },
    StressCase {
        name: "punct-only",
        koe: "。。。？？？、、、",
    },
    StressCase {
        name: "interior-nul",
        koe: "あ\0い",
    },
];

fn main() {
    yukumobotics::startup();

    let stack = demo::aqtk10_bench::TASK_STACK;
    let worker = thread::Builder::new()
        .name("aqtk10-bench".into())
        .stack_size(stack)
        .spawn(run_bench)
        .expect("spawn aqtk10 bench thread");
    if let Err(err) = worker.join() {
        error!("aqtk10 bench thread panicked: {err:?}");
    }
}

fn run_bench() {
    let repeats = demo::aqtk10_bench::REPEATS.max(1) as usize;
    info!(
        "AQ10 bench start: cpu=240 MHz, repeats={repeats}, stack={} bytes",
        demo::aqtk10_bench::TASK_STACK
    );
    log_heap("boot");

    let init_started = Instant::now();
    aqtk10::init();
    info!("init {} us", init_started.elapsed().as_micros());
    log_heap("after-init");
    log_stack("after-init");

    for koe in PHRASES {
        bench_phrase(koe, repeats);
        log_stack(koe);
    }

    for text in [
        "我在听。",
        "请重新连接，正在调节音量。",
        "银行正在播放音乐。",
    ] {
        let started = Instant::now();
        for _ in 0..repeats {
            std::hint::black_box(aqtk10::mandarin::chunks(text, 128).unwrap());
        }
        let lookup_us = started.elapsed().as_micros() / repeats as u128;
        let started = Instant::now();
        let chunks = aqtk10::koe_chunk::prepare_chunks(text).expect("Mandarin bench frontend");
        info!(
            "mandarin {text}: lookup+render avg {lookup_us} us, full frontend {} us, {} chunks",
            started.elapsed().as_micros(),
            chunks.len()
        );
        for chunk in chunks {
            bench_phrase(&chunk, repeats);
        }
    }
    stress_lengths();
    for case in STRESS {
        stress_case(case.name, case.koe);
    }

    log_heap("after-bench");
    log_stack("after-bench");
    info!("AQ10 bench done");
    loop {
        thread::park();
    }
}

fn bench_phrase(koe: &str, repeats: usize) {
    let first_started = Instant::now();
    let first = match aqtk10::synthesize_utf8(Aqtk10Voice::F1, koe) {
        Ok(wav) => wav,
        Err(code) => {
            error!("synth failed for {koe}: {code}");
            return;
        }
    };
    let first_us = first_started.elapsed().as_micros();
    let (wav_bytes, sample_rate, audio_ms) = wav_stats(first.as_bytes());
    drop(first);

    let mut min_us = u128::MAX;
    let mut max_us = 0u128;
    let mut sum_us = 0u128;
    for _ in 0..repeats {
        let started = Instant::now();
        match aqtk10::synthesize_utf8(Aqtk10Voice::F1, koe) {
            Ok(wav) => drop(wav),
            Err(code) => {
                error!("synth failed for {koe}: {code}");
                return;
            }
        }
        let elapsed = started.elapsed().as_micros();
        min_us = min_us.min(elapsed);
        max_us = max_us.max(elapsed);
        sum_us += elapsed;
    }
    let avg_us = sum_us / repeats as u128;
    let rtf = if audio_ms == 0 {
        0.0
    } else {
        avg_us as f64 / (audio_ms as f64 * 1000.0)
    };
    info!(
        "phrase {koe}: first {first_us} us, min {min_us} us, avg {avg_us} us, max {max_us} us, wav {wav_bytes} B, {sample_rate} Hz, audio {audio_ms} ms, rtf {rtf:.4}"
    );
    log_heap(koe);
}

fn stress_lengths() {
    // 过长输入会生成数 MiB WAV，并长时间占住 CPU0。栈压测把长度停在仍能完整合成的范围。
    let medium = "きょうはいいてんきですね。".repeat(4);
    let long = "きょうはいいてんきですね。これはごうせいそくどのそくていです。".repeat(4);
    stress_case("len-medium", &medium);
    stress_case("len-long", &long);
}

fn stress_case(name: &str, koe: &str) {
    let started = Instant::now();
    match aqtk10::synthesize_utf8(Aqtk10Voice::F1, koe) {
        Ok(wav) => {
            let (wav_bytes, sample_rate, audio_ms) = wav_stats(wav.as_bytes());
            info!(
                "stress {name}: ok {} us, koe {} B, wav {wav_bytes} B, {sample_rate} Hz, audio {audio_ms} ms",
                started.elapsed().as_micros(),
                koe.len()
            );
        }
        Err(code) => {
            info!(
                "stress {name}: err {code} {} us, koe {} B",
                started.elapsed().as_micros(),
                koe.len()
            );
        }
    }
    log_stack(name);
}

fn wav_stats(bytes: &[u8]) -> (usize, u32, u128) {
    let sample_rate = aqtk10::wav_sample_rate(bytes).unwrap_or(0);
    let pcm = aqtk10::wav_pcm16_mono(bytes).unwrap_or(&[]);
    let samples = pcm.len() / 2;
    let audio_ms = if sample_rate == 0 {
        0
    } else {
        samples as u128 * 1000 / sample_rate as u128
    };
    (bytes.len(), sample_rate, audio_ms)
}

fn log_heap(tag: &str) {
    let internal_free = unsafe { heap_caps_get_free_size(MALLOC_CAP_INTERNAL) };
    let internal_min = unsafe { heap_caps_get_minimum_free_size(MALLOC_CAP_INTERNAL) };
    let internal_largest = unsafe { heap_caps_get_largest_free_block(MALLOC_CAP_INTERNAL) };
    let spiram_total = unsafe { heap_caps_get_total_size(MALLOC_CAP_SPIRAM) };
    let spiram_free = unsafe { heap_caps_get_free_size(MALLOC_CAP_SPIRAM) };
    let spiram_min = unsafe { heap_caps_get_minimum_free_size(MALLOC_CAP_SPIRAM) };
    let spiram_largest = unsafe { heap_caps_get_largest_free_block(MALLOC_CAP_SPIRAM) };
    info!(
        "heap {tag}: internal free {internal_free} min {internal_min} largest {internal_largest}; spiram total {spiram_total} free {spiram_free} min {spiram_min} largest {spiram_largest}"
    );
}

fn log_stack(tag: &str) {
    let handle = unsafe { xTaskGetCurrentTaskHandle() };
    // ESP-IDF 把 StackType_t 定义成 u8，high water mark 的单位已经是字节。
    let unused_bytes = unsafe { uxTaskGetStackHighWaterMark(handle) } as usize;
    let stack_bytes = demo::aqtk10_bench::TASK_STACK;
    info!(
        "stack {tag}: unused {unused_bytes} bytes, used {} of {stack_bytes}",
        stack_bytes.saturating_sub(unused_bytes)
    );
}
