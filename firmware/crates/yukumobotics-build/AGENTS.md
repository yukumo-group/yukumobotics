# 构建期 env

`emit_env` 从 crate 目录向上读到 `firmware/.env`，按调用方给出的键写入 `cargo:rustc-env`。只对已经存在的 `.env` 声明 `rerun-if-changed`。缺键时写空字符串并给出 warning。不要把凭据打进日志。
