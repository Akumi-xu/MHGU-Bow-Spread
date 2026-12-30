## [当前源码 / Current source · v1.0.0-Relink](relink/BUILD.md)

`bow-spread` · [源码 / Code](relink/01_plugins/bow_spread/src/lib.rs) · [构建说明 / Build guide](relink/BUILD.md)

本次更新仅同步 Relink 正式版源码和构建资料。安装包与 Release 保持原样，下方既有下载对应各自标注的版本。构建所需的游戏资源、工具链和私有输入请在本地准备。

This update adds the current Relink source and build notes only. Existing packages and releases retain their listed versions. Supply the required game assets, toolchain and private inputs locally.

---

# MHGU 弓散射角度

[下载安装包](https://github.com/Akumi-xu/MHGU-Bow-Spread/releases/download/v1.0.0-Recomp/MHGU_Bow_Spread_v1.0.0-Recomp.zip) · [版本发布页](https://github.com/Akumi-xu/MHGU-Bow-Spread/releases/tag/v1.0.0-Recomp)

v1.0.0-Recomp 适用于 Windows Recomp 0.18.1（Forge 2.0.0，GU 1.4.0）。散射 Lv1–5 各自以原版水平扇面为基准。普通放箭和刚射使用散射箭型时都会应用设置。角度会改变实际落点。

## 安装与调节

将包内的 `romfs` 解压到 `Windows-MHGURecomp/mods/MHGU_BOW_SPREAD/`，在 Recomp 的 Mods 页面启用本 MOD，再重启游戏。

编辑 MOD 目录下的 `romfs/nativeNX/plugins/bow_spread.ini`，保存后重启。

| `spread_percent` | 水平扇面 |
| ---: | --- |
| 0 | 水平偏角归零 |
| 50 | 原版一半，默认 |
| 100 | 原版 |
| 200 | 原版的两倍 |

参数接受 0–200 的整数。设为 0 时，实际飞行轨迹仍可能有轻微分离。缺少 INI 时采用 50，文件存在但配置无效时采用 100。卸载时在 Mods 中禁用或移除本 MOD，再重启。

## 构建与验证

参见 [独立构建说明](BUILD.md)。Windows Recomp 0.18.1 单人实测覆盖散射 Lv1–5、Lv3 刚射和连射对照。其它平台和联机尚待验证。排查加载时可在 Recomp 的 log.txt 搜索 bow_spread。

基于 [MHGU Recomp](https://github.com/morerokk/MHGURecomp) 和 [MHGU Forge Rust SDK](https://crates.io/crates/mhgu-forge)，由 Codex 协助开发和验证。
