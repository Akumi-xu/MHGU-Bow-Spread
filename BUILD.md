# 独立构建

将源码解压到英文路径，进入 `bow_spread` 目录。需要 Rust nightly（含 `rust-src`）、`cargo-forge` 和 Arm GNU Toolchain 的 `arm-none-eabi-gcc`。编译器可加入 PATH，或把环境变量 `CARGO_TARGET_ARMV7A_NONE_EABI_LINKER` 指向该编译器。

在 PowerShell 中执行。

```powershell
cargo forge build --release
```

生成的 `bow_spread.nro` 位于工程根目录。把它与 `install/bow_spread.ini` 放入 MOD 的 `romfs/nativeNX/plugins/`。安装与调参见 `install/说明.txt`。

原版 v1.0.0-Recomp 使用 Rust 1.101.0-nightly（2026-10-24）和 Arm GCC 15.2.1 构建。依赖版本见 `Cargo.lock`，构建无需游戏文件。
