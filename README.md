# BazaarPlusPlus · Linux / Steam Proton

[English](README_en.md) · [上游 BazaarPlusPlus](https://github.com/BazaarPlusPlus/BazaarPlusPlus) · [社区 Releases](https://github.com/yceachan/BazaarPlusPlus/releases)

![版本](https://img.shields.io/badge/version-6.9.6-6dd9a0?style=flat-square)

BazaarPlusPlus 的非官方社区版，面向通过 Steam Proton 运行《The Bazaar》的 x86-64 Linux 用户。在线服务和[数据上传规则](https://github.com/BazaarPlusPlus/BazaarPlusPlus#功能)沿用上游。

## 安装

安装器在 Linux 上原生运行。它会查找原生 Steam、Flatpak Steam 和 Snap Steam 的游戏库，将 BepInEx 和社区版 BPP 装到游戏目录。游戏和模组都由 Steam Proton 运行。

退出游戏，从 [社区 Releases](https://github.com/yceachan/BazaarPlusPlus/releases) 选择一个 x86-64 安装包。将命令中的文件名换成实际下载的文件名。

| 格式 | 安装与启动 |
| --- | --- |
| Fedora RPM | 首次安装用 `sudo dnf install ./文件名.rpm`，更新用 `sudo dnf upgrade ./文件名.rpm`。 |
| Debian 12 DEB | 安装或更新用 `sudo apt install ./文件名.deb`。 |
| AppImage | 执行 `chmod +x ./文件名.AppImage`，再运行 `./文件名.AppImage`。若 FUSE 挂载失败，可用 `./文件名.AppImage --appimage-extract-and-run`。 |

需要将回放导出为视频时，建议在启动游戏前[安装 FFmpeg](#回放录屏)。普通回放无需 FFmpeg。

使用 RPM 或 DEB 时，在应用菜单搜索 `bpp`，打开 **BazaarPlusPlus Proton**。AppImage 会直接打开安装器。确认游戏目录后，按提示安装或更新模组。

模组安装完成后，可选两种启动方式。

1. **从 BPP 安装器启动。** 在 **BazaarPlusPlus Proton** 中点击「启动游戏」。首次若显示「复制 Steam 启动选项」，按第 2 项设置后，回到安装器点击「启动游戏」。
2. **直接从 Steam 启动。** 在 Steam 库打开《The Bazaar》的「属性 → 通用 → 启动选项」，添加下面一行。已有参数时合并设置，保留一处 `%command%`。配置一次后，后续可直接从 Steam 库启动。

   ```text
   WINEDLLOVERRIDES="winhttp.dll=n,b" %command%
   ```

主菜单出现「卡牌图鉴」即表示模组已加载。

## 回放录屏

录屏需要 Linux 主机上的 FFmpeg 和支持 H.264 硬件编码的显卡驱动。若游戏提示「视频录制器不可用」，先在 Linux 终端运行 `ffmpeg -version`。如果找不到命令，按系统安装 FFmpeg。

| 系统 | 安装命令 |
| --- | --- |
| Fedora | `sudo dnf install ffmpeg-free` |
| Debian / Ubuntu | `sudo apt install ffmpeg` |

安装后，从 BPP 安装器重新启动游戏，让录制进程加载 FFmpeg。

录制进程优先尝试 NVIDIA NVENC（`h264_nvenc`）。若不可用，再依次探测 AMD 或 Intel 的 VA-API 设备（`h264_vaapi`）。可用 `BPP_VAAPI_DEVICE=/dev/dri/renderD128` 指定 VA-API 设备，NVENC 仍然优先。使用 `vainfo` 检查驱动时，H.264 配置下应有编码入口，例如 `VAEntrypointEncSlice`。

直接从 Steam 启动游戏时，先在终端运行以下命令并保持终端打开。AppImage 用户将 `bppinstaller` 换成 AppImage 文件路径。

```sh
bppinstaller --proton-replay-host "/absolute/path/to/The Bazaar"
```

视频按日期保存到 Linux 视频目录下的 `CombatReplayVideos`，通常是 `~/Videos/CombatReplayVideos`。

## 维护

社区版以[上游 Windows 正式版](https://cdn.bazaarplusplus.com/installer/latest/windows-x86_64.json)为基线。[社区 CI](https://github.com/yceachan/BazaarPlusPlus/actions/workflows/community-mod-checks.yml) 日常验证 Linux 安装器和 Windows 正式服模组，发布时加测 macOS。

[开发与验收](docs/development.md#linux-steam-proton) · [Linux 打包](bazaarplusplus-installer/docs/release.md#proton-community-packages) · [自建 Cloudflare R2 CI（含扫码登录分支）](https://github.com/yceachan/BazaarPlusPlus/blob/ededc6db46c22fdc13634902b04661a028b5a9e2/docs/fork-r2-ci.md)

## 社区贡献

**Issues first，先聊聊你想做的事。** 我们非常欢迎大家用 AI 辅助编程，向社区版提交公开的 PR。我们尊重每一位开发者通过公开贡献参与开源建设的意愿，也希望大家尊重这个项目的协作节奏。

在 vibe coding 时代，审查一份改动的成本往往远高于写出代码的成本。维护者要理解它解决了谁的问题，验证它对现有功能的影响，还要考虑今后由谁维护。跳过讨论直接提交的 PR，即使实现完整，也可能偏离社区的方向。遇到成批投来的相似改动，我们也很难判断背后是真实需求，还是机器人在各个仓库里扫描任务、批量灌水。

我们希望把审查时间用在大家都愿意长期维护的功能上，也让你在投入时间之前就知道自己的想法能否在这里落地。

1. **先开 [Issue](https://github.com/yceachan/BazaarPlusPlus/issues)。** 请说说使用场景、遇到的问题、为什么想改，以及你打算怎么设计。如果已经动手了，欢迎直接贴出自己 fork 的实现分支或对比链接，附上验证方法。
2. **确认方向。** 维护者了解背景、认可改动方向后，会在你的 Issue 下单独回复 `show me the code`。机器人会将你的 GitHub 账号加入批准名单，并在这条回复上标记 🚀。
3. **提交 PR。** 请在 PR 中关联讨论过的 Issue，方便大家接着审查。账号只需批准一次，后续 PR 无需逐次申请。做新功能时，仍请先在 Issue 里讨论。

默认只有仓库协作者可以直接提交 PR。对于尚未获批的外部贡献者，GitHub Actions 会自动关闭 PR，并引导作者先来讨论。

贡献请遵循《The Bazaar》的 [Mod Policy](https://www.playthebazaar.com/mod-policy)。

## 许可证

[MIT](LICENSE)
