//! 平台无关的数字音频电平分析。无需堆分配、浮点数或硬件外设。

/// PCM24 范围为 -2^23..=2^23-1；定期 reset 保持统计窗口有界。
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RmsAccumulator {
    sum_squares: u64,
    count: u32,
}

impl RmsAccumulator {
    pub const fn new() -> Self {
        Self {
            sum_squares: 0,
            count: 0,
        }
    }

    pub fn add(&mut self, sample: i32) {
        let s = sample as i64;
        self.sum_squares = self.sum_squares.saturating_add((s * s) as u64);
        self.count = self.count.saturating_add(1);
    }

    pub const fn count(&self) -> u32 {
        self.count
    }

    pub const fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// 空窗口返回 0；计数或平方和饱和后应重置窗口。
    pub fn mean_square(&self) -> u64 {
        if self.count == 0 {
            return 0;
        }
        self.sum_squares / (self.count as u64)
    }

    pub fn rms(&self) -> u32 {
        self.mean_square().isqrt() as u32
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }
}

/// 整数一阶低通滤波器，alpha=1/4。
/// 上升时向上取整、下降时向下取整，避免整数截断导致卡在目标值之前。
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct BrightnessFilter {
    value: u8,
}

impl BrightnessFilter {
    pub const fn new() -> Self {
        Self { value: 0 }
    }

    pub fn update(&mut self, target: u8) -> u8 {
        let prev = self.value as u16;
        let t = target as u16;
        let next = if t > prev {
            (t + 3 * prev).div_ceil(4)
        } else {
            (t + 3 * prev) / 4
        };
        self.value = next as u8;
        self.value
    }

    pub const fn value(&self) -> u8 {
        self.value
    }

    pub fn reset(&mut self) {
        self.value = 0;
    }
}
