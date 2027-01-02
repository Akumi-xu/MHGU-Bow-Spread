# 弓散射角度 / Bow Spread · v1.0-Relink

[下载通用包 / Download ZIP](https://github.com/Akumi-xu/MHGU-Bow-Spread/releases/download/v1.0-Relink/BowSpread_v1.0-Relink.zip) · [发布页 / Release](https://github.com/Akumi-xu/MHGU-Bow-Spread/releases/tag/v1.0-Relink) · [构建说明 / Build](https://github.com/Akumi-xu/MHGU-Bow-Spread/blob/v1.0-Relink/relink/BUILD.md)

`bow-spread` · MHGU 1.4.0 · MHGUXX-Relink

本版改用 Relink 运行时接口，不需要 Forge。修正存档配置目录的处理。Windows x64 在 Linux Wine 下与其他模块正反序混装并进入任务，未覆盖所有玩法分支。Android ARM64 仅交叉编译。

This build uses Relink runtime services without Forge and resolves settings in the game save slot. Windows x64 entered quests in both load orders under Wine. Not every gameplay path was exercised. Android ARM64 was cross-compiled only.

退出游戏并备份存档和配置，停用同功能旧版。将 ZIP 合并到当前 Relink 数据根目录，保留个人设置和启用顺序。启用 `bow-spread` 后重启。卸载时停用并移出该模块和随附的专用资源。

Exit the game and back up saves and settings. Disable older equivalents. Merge the ZIP into the active Relink data root, preserving personal settings and load order. Enable `bow-spread` and restart. To uninstall, disable the module and remove its folder and dedicated resources.

[操作、设置与限制 / Controls, settings and limitations](docs/guide-v1.0-Relink.txt)

---

## 旧版资料 / Previous versions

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
