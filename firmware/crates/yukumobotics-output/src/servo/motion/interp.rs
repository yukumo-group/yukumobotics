//! 按轴把关键帧插成当前脉宽。

use std::collections::BTreeMap;

use super::thread::Keyframe;
use yukumobotics_config::ServoAxis;

pub fn clamp_us(axis: &ServoAxis, us: u32) -> u32 {
    us.clamp(axis.min_us, axis.max_us)
}

pub fn sample(frames: &[Keyframe], t_ms: u32, axes: &[ServoAxis]) -> Vec<(u8, u32)> {
    let mut by_axis: BTreeMap<&str, Vec<&Keyframe>> = BTreeMap::new();
    for frame in frames {
        by_axis.entry(frame.axis.as_str()).or_default().push(frame);
    }
    let mut out = Vec::new();
    for axis in axes {
        let Some(points) = by_axis.get(axis.name.as_str()) else {
            continue;
        };
        if let Some(us) = pulse_at(points, t_ms) {
            out.push((axis.channel, clamp_us(axis, us)));
        }
    }
    out
}

fn pulse_at(points: &[&Keyframe], t_ms: u32) -> Option<u32> {
    if points.is_empty() {
        return None;
    }
    let mut ordered = points.to_vec();
    ordered.sort_by_key(|frame| frame.t_ms);
    if t_ms <= ordered[0].t_ms {
        return Some(ordered[0].us);
    }
    for pair in ordered.windows(2) {
        let start = pair[0];
        let end = pair[1];
        if t_ms > end.t_ms {
            continue;
        }
        let span = end.t_ms.saturating_sub(start.t_ms).max(1);
        let done = t_ms.saturating_sub(start.t_ms);
        let delta = end.us as i64 - start.us as i64;
        let us = start.us as i64 + delta * done as i64 / span as i64;
        return Some(us.max(0) as u32);
    }
    Some(ordered[ordered.len() - 1].us)
}

pub fn duration_ms(frames: &[Keyframe]) -> u32 {
    frames.iter().map(|frame| frame.t_ms).max().unwrap_or(0)
}
