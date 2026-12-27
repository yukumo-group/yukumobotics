//! 局域网配置页 HTML。字段由页面脚本按 `/api/config` 生成。

pub const PAGE: &str = concat!(
    include_str!("page.html"),
    "<script>\n",
    include_str!("hints.js"),
    include_str!("servo.js"),
    include_str!("adv.js"),
    include_str!("page.js"),
    "</script>\n</body>\n</html>\n"
);
