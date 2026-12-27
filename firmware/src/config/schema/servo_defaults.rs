//! 把编译期 `[[servo]]` 列表转成运行时缺省轴。

use super::defaults::ServoAxis;
use crate::config::servo;

pub fn from_compiled() -> Vec<ServoAxis> {
    (0..servo::COUNT)
        .map(|index| ServoAxis {
            calibrated: false,
            channel: servo::CHANNEL[index],
            min_us: servo::MIN_US[index],
            max_us: servo::MAX_US[index],
            mid_us: servo::MID_US[index],
            name: servo::NAME[index].to_string(),
            description: servo::DESCRIPTION[index].to_string(),
        })
        .collect()
}
