//! 组装系统提示：角色设定加上各工具 prompt，以及当前可操作舵机。

use yukumobotics_config::snapshot;

pub fn system_prompt() -> String {
    let cfg = snapshot();
    let mut axes = String::from("可操作舵机：");
    let calibrated = yukumobotics_config::runtime::calibrated_axes();
    if calibrated.is_empty() {
        axes.push_str("当前没有配置舵机。");
    } else {
        for (index, axis) in calibrated.iter().enumerate() {
            if index > 0 {
                axes.push('；');
            }
            axes.push_str(&format!(
                "{}（{}，{}-{} µs，中位 {}）",
                axis.name, axis.description, axis.min_us, axis.max_us, axis.mid_us
            ));
        }
        axes.push('。');
    }
    format!(
        "{}\n\n{}\n\n{}\n\n{}\n\n{}\n\n{}",
        cfg.prompts.role,
        yukumobotics_tts::speak_prompt(),
        cfg.prompts.set_led,
        cfg.prompts.pose,
        cfg.prompts.animation,
        axes
    )
}
