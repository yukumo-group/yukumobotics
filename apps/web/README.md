# Yukumo 设备网页

在 `apps/web` 使用 Node.js 24 和 pnpm 12。`pnpm install --frozen-lockfile` 后，执行 `pnpm test` 和 `pnpm build`。从 `firmware` 运行 Cargo 时，[构建脚本](../../firmware/build.rs)会自动调用 Vite，将 HTML 和 gzip 压缩的 JS、CSS 写到 `OUT_DIR/web`，由 Rust 直接嵌入，不需要上传 `dist`。字体与 Material Symbols 从 CDN 加载；离线使用系统字体和随包的 SVG 子集。

开发时可运行 `YUKUMO_DEVICE=http://设备地址 pnpm dev`，默认代理到 `http://192.168.4.1`。**代理请求会操作真实设备**，调试时先断开底盘电机与舵机电源。`/` 是遥控，`/context` 是对话，`/config` 是设置。未连上家庭 Wi-Fi 时设备进入离线模式，热点上可打开完整界面，主导航增加「配网」(`/setup`)。连上家庭网后 `/setup` 跳到「设置 → 网络配置」（`/config#wifi`）。关闭 NimBLE 的固件没有遥控入口。

设置分类、控件、约束及操作由 `GET /api/config/schema` 提供。新增参数时修改[固件清单](../../firmware/src/config/web/schema.json)和对应 Rust 类型、校验；硬件组由[硬件声明](../../firmware/hardware-components.toml)生成。前端保留未展示字段，整份提交至 `PUT /api/config`。服务密钥留空保留，Wi-Fi 凭据只走配网接口。

回中测试发送 `POST /api/servos/center`（`X-Yukumo-Action: confirmed`），不传目标脉宽。设备使用每轴已保存的中位，202 表示已接受指令，不代表机械到位。见[舵机操作说明](../../docs/software/FIRMWARE.md#舵机校准)。
