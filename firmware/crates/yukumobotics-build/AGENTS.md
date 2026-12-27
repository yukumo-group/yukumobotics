# 构建期 env

`emit_env` 读取 `firmware/.env` 与仓库根 `.env`，按调用方给出的键写入 `cargo:rustc-env`。缺键时写空字符串并给出 warning。不要把凭据打进日志。
