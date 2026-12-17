# BazaarPlusPlus · Linux / Steam Proton

[English](README_en.md) · [上游 BazaarPlusPlus](https://github.com/BazaarPlusPlus/BazaarPlusPlus) · [社区 Releases](https://github.com/yceachan/BazaarPlusPlus/releases)

![版本](https://img.shields.io/badge/version-6.6.0-6dd9a0?style=flat-square)

BazaarPlusPlus 的非官方社区版，面向通过 Steam Proton 运行《The Bazaar》的 x86-64 Linux 用户。在线服务和[数据上传规则](https://github.com/BazaarPlusPlus/BazaarPlusPlus#功能)沿用上游。

## 安装

安装器在 Linux 上原生运行。它会查找原生 Steam、Flatpak Steam 和 Snap Steam 的游戏库，将 BepInEx 和社区版 BPP 装到游戏目录。游戏和模组都由 Steam Proton 运行。

退出游戏，从 [社区 Releases](https://github.com/yceachan/BazaarPlusPlus/releases) 选择一个 x86-64 安装包。将命令中的文件名换成实际下载的文件名。

| 格式 | 安装与启动 |
| --- | --- |
| Fedora RPM | 首次安装用 `sudo dnf install ./文件名.rpm`，更新用 `sudo dnf upgrade ./文件名.rpm`。 |
| Debian 12 DEB | 安装或更新用 `sudo apt install ./文件名.deb`。 |
| AppImage | 执行 `chmod +x ./文件名.AppImage`，再运行 `./文件名.AppImage`。若 FUSE 挂载失败，可用 `./文件名.AppImage --appimage-extract-and-run`。 |

使用 RPM 或 DEB 时，在应用菜单搜索 `bpp`，打开 **BazaarPlusPlus Proton**。AppImage 会直接打开安装器。确认游戏目录后，按提示安装或更新模组。

模组安装完成后，可选两种启动方式。

1. **从 BPP 安装器启动。** 在 **BazaarPlusPlus Proton** 中点击「启动游戏」。首次若显示「复制 Steam 启动选项」，按第 2 项设置后，回到安装器点击「启动游戏」。
2. **直接从 Steam 启动。** 在 Steam 库打开《The Bazaar》的「属性 → 通用 → 启动选项」，添加下面一行。已有参数时合并设置，保留一处 `%command%`。配置一次后，后续可直接从 Steam 库启动。

   ```text
   WINEDLLOVERRIDES="winhttp.dll=n,b" %command%
   ```

主菜单出现「卡牌图鉴」即表示模组已加载。

## 回放录屏

普通回放无需 FFmpeg。要导出视频，请在 Linux 主机上安装 FFmpeg，确保安装器能从 `PATH` 找到 `ffmpeg`，并确认显卡驱动支持 H.264 硬件编码。

录制进程优先尝试 NVIDIA NVENC（`h264_nvenc`）。若不可用，再依次探测 AMD 或 Intel 的 VA-API 设备（`h264_vaapi`）。可用 `BPP_VAAPI_DEVICE=/dev/dri/renderD128` 指定 VA-API 设备，NVENC 仍然优先。使用 `vainfo` 检查驱动时，H.264 配置下应有编码入口，例如 `VAEntrypointEncSlice`。

从安装器点击「启动游戏」会同时启动录制进程。直接从 Steam 启动时，可以先在终端运行以下命令。AppImage 用户将 `bppinstaller` 换成 AppImage 文件路径。

```sh
bppinstaller --proton-replay-host "/absolute/path/to/The Bazaar"
```

视频按日期保存到 Linux 视频目录下的 `CombatReplayVideos`，通常是 `~/Videos/CombatReplayVideos`。

## 维护

社区版以[上游正式发布](https://github.com/BazaarPlusPlus/BazaarPlusPlus/releases)为基线。[社区 CI](https://github.com/yceachan/BazaarPlusPlus/actions/workflows/community-mod-checks.yml) 验证 Linux 安装器和 Windows、macOS 正式服模组。各渠道的快照状态见运行摘要。

[开发与验收](docs/development.md#fedora--steam-proton) · [Linux 打包](bazaarplusplus-installer/docs/release.md#proton-community-packages) · [自建 Cloudflare R2 CI（含扫码登录分支）](https://github.com/yceachan/BazaarPlusPlus/blob/ededc6db46c22fdc13634902b04661a028b5a9e2/docs/fork-r2-ci.md)

贡献请遵循《The Bazaar》的 [Mod Policy](https://www.playthebazaar.com/mod-policy)。

## 许可证

[MIT](LICENSE)
