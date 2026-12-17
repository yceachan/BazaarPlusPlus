# BazaarPlusPlus · Linux / Steam Proton

[English](README_en.md) · [上游 BazaarPlusPlus](https://github.com/BazaarPlusPlus/BazaarPlusPlus) · [社区 Releases](https://github.com/yceachan/BazaarPlusPlus/releases)

![版本](https://img.shields.io/badge/version-6.6.0-6dd9a0?style=flat-square)

BazaarPlusPlus 的非官方社区版，面向通过 Steam Proton 运行《The Bazaar》的 x86-64 Linux 用户。在线服务和[数据上传规则](https://github.com/BazaarPlusPlus/BazaarPlusPlus#功能)沿用上游。

## 适配

**安装器在 Linux 上原生运行，游戏和游戏内模组在 Steam Proton 中运行。**

1. **Linux 安装器。** RPM 和 DEB 提供同一个原生 Tauri 启动器，带系统应用菜单入口。它识别 Steam 游戏库，把社区 BPP 插件和上游 Windows 版的 BepInEx、依赖装进游戏目录。 [安装说明](#安装)
2. **Proton 加载模组。** Proton 加载 BepInEx 提供的 `winhttp.dll`，由 BepInEx 加载 BPP。游戏内继续使用上游在线服务。
3. **随上游更新。** 社区 fork 跟随上游 `master`。构建社区安装包前，先核对官方 Windows 发布版本、安装包 SHA‑256 和当前 Steam 游戏程序集摘要。匹配后用社区编译的插件组装 Payload，再分别打包和验证。

## 安装

1. 从 [社区 Releases](https://github.com/yceachan/BazaarPlusPlus/releases/latest) 下载对应安装包。
   - Fedora x86_64（RPM）使用 `sudo dnf install ./文件名.rpm`。已安装旧版 RPM 时，可用 `sudo dnf upgrade ./文件名.rpm` 更新。
   - Debian 12 amd64（DEB）使用 `sudo apt install ./文件名.deb`。
   - Other Linux（AppImage）下载 `*.AppImage`，赋予执行权限（`chmod +x ./文件名.AppImage`），直接运行，无需安装；在任意 Linux 系统上均可运行。
2. 退出游戏，在系统应用菜单搜索 `bpp`，打开 **BazaarPlusPlus Proton**。确认 Steam 游戏目录后，按安装器提示安装或更新模组。

模组安装完成后，可选两种启动方式。

1. **从 BPP 安装器启动。** 在 **BazaarPlusPlus Proton** 中点击「启动游戏」。首次若显示「复制 Steam 启动选项」，按第 2 项设置后，回到安装器点击「启动游戏」。
2. **直接从 Steam 启动。** 在 Steam 库打开《The Bazaar》的「属性 → 通用 → 启动选项」，添加下面一行。已有参数时合并设置，保留一处 `%command%`。配置一次后，后续可直接从 Steam 库启动。

   ```text
   WINEDLLOVERRIDES="winhttp.dll=n,b" %command%
   ```

主菜单出现「卡牌图鉴」即表示模组已加载。

> 6.5.1-r2 的验证主机是 Fedora 44。RPM 在 Fedora 上构建和验包。DEB 通过 Bubblewrap（`bwrap`）进入 Debian 12 用户空间构建，并在该环境完成安装和命令行启动检查。游戏内回放录屏在 Fedora 的 Steam Proton 环境实测。

## 回放录屏

社区版用 Unity 的 D3D11 GPU 转换 NV12，再由 Linux 主机的 FFmpeg 进行 H.264 硬件编码。录制主机优先使用 `h264_nvenc`（NVIDIA 驱动），不可用时回退到 `h264_vaapi`（AMD/Intel 的 Mesa VAAPI 驱动），自动选择 `/dev/dri/renderD*`，也可用 `BPP_VAAPI_DEVICE` 指定设备。使用 **BazaarPlusPlus Proton → 启动游戏**，安装器会同时启动录制进程。成品按日期保存到 Linux 视频目录下的 `CombatReplayVideos`，默认是 `~/Videos/CombatReplayVideos`。普通回放无需 FFmpeg。

直接从 Steam 启动游戏时，可先在 Linux 终端启动主机录制进程。

```sh
bppinstaller --proton-replay-host "/absolute/path/to/The Bazaar"
```

## 维护

本分支跟随上游 `master`。维护者通过 Dot 汇总上游提交、桌面发布和 Steam 游戏兼容状态。上游 Windows Payload 与当前 Steam 游戏版本匹配后，验证并发布社区安装包。

[开发与验收](docs/development.md#fedora--steam-proton) · [RPM 与 DEB 打包](bazaarplusplus-installer/docs/release.md#proton-community-packages)

贡献请遵循《The Bazaar》的 [Mod Policy](https://www.playthebazaar.com/mod-policy)。

## 许可证

[MIT](LICENSE)
