//! 组装系统提示：角色设定加上各工具 prompt，以及当前可操作舵机。

pub fn system_prompt() -> String {
    let prompts = crate::settings::PROMPTS.get();
    let mut axes = String::from("可操作舵机：");
    let calibrated = crate::settings::CALIBRATED_AXES.get();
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
        prompts.role,
        yukumobotics_tts::speak_prompt(),
        prompts.set_led,
        prompts.pose,
        prompts.animation,
        axes
    )
}
