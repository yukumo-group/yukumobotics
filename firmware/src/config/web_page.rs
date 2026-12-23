//! 局域网配置页 HTML。字段由页面脚本按 `/api/config` 生成。

pub const PAGE: &str = concat!(
    include_str!("web_page.html"),
    "<script>\n",
    include_str!("web_hints.js"),
    include_str!("web_servo.js"),
    include_str!("web_adv.js"),
    include_str!("web_page.js"),
    "</script>\n</body>\n</html>\n"
);
