//! 履带车局域网主页面。

pub const PAGE: &str = concat!(
    include_str!("page.html"),
    "<script>\n",
    include_str!("page.js"),
    "</script>\n</body>\n</html>\n"
);
