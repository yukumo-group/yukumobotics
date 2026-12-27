//! 动画关键帧：时间、轴名和脉宽。

#[derive(Clone, Debug)]
pub struct Keyframe {
    pub t_ms: u32,
    pub axis: String,
    pub us: u32,
}
