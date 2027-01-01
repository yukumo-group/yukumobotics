//! 灯色亮度限制。主机上可单独跑这里的测试。

/// 把 RGB 最亮通道压到 `max` 以内，并按同一比例缩小另外两路，色相保持不变。
pub fn clamp_brightness(r: u8, g: u8, b: u8, max: u8) -> (u8, u8, u8) {
    let peak = r.max(g).max(b);
    if peak == 0 || peak <= max {
        return (r, g, b);
    }
    let peak = u16::from(peak);
    let max = u16::from(max);
    (
        ((u16::from(r) * max) / peak) as u8,
        ((u16::from(g) * max) / peak) as u8,
        ((u16::from(b) * max) / peak) as u8,
    )
}

#[cfg(test)]
mod tests {
    use super::clamp_brightness;

    #[test]
    fn leaves_colors_already_within_the_limit() {
        assert_eq!(clamp_brightness(12, 8, 4, 18), (12, 8, 4));
        assert_eq!(clamp_brightness(0, 0, 0, 18), (0, 0, 0));
        assert_eq!(clamp_brightness(255, 128, 0, 255), (255, 128, 0));
    }

    #[test]
    fn scales_the_brightest_channel_down_to_the_limit() {
        assert_eq!(clamp_brightness(255, 255, 255, 18), (18, 18, 18));
        assert_eq!(clamp_brightness(47, 125, 255, 18), (3, 8, 18));
        assert_eq!(clamp_brightness(255, 0, 64, 18), (18, 0, 4));
    }

    #[test]
    fn zero_limit_turns_the_led_off() {
        assert_eq!(clamp_brightness(255, 80, 16, 0), (0, 0, 0));
    }
}
