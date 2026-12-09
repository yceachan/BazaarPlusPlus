# BazaarPlusPlus · Fedora / Steam Proton

[English](README_en.md) · [上游 BazaarPlusPlus](https://github.com/BazaarPlusPlus/BazaarPlusPlus) · [社区 Releases](https://github.com/yceachan/BazaarPlusPlus/releases)

![版本](https://img.shields.io/badge/version-6.5.1-6dd9a0?style=flat-square)

本项目是对BazaarPlusPlus的社区fork，旨在完善。模组功能、在线服务和[数据上传规则](https://github.com/BazaarPlusPlus/BazaarPlusPlus#功能)沿用上游。

## 适配

这个模组的 Linux 适配分两层：**安装器在 Fedora 上原生运行，游戏和游戏内模组一起在 Steam Proton 里运行。**

1. **Fedora 安装器。** RPM 安装的是原生 Tauri 启动器，带系统应用菜单入口。它识别 Steam 游戏库，把社区 BPP 插件和上游 Windows 版的 BepInEx、依赖装进游戏目录。启动器里的「启动游戏」也会打开同一个 Steam 游戏条目。 [安装说明](#安装)
2. **Proton 加载模组。** 在 Steam 里给《The Bazaar》设置一次 `WINEDLLOVERRIDES="winhttp.dll=n,b" %command%`，让 Proton 优先加载 BepInEx 提供的 `winhttp.dll`，再由 BepInEx 加载 BPP。此后可以直接从 Steam 库启动游戏。游戏内继续使用上游在线服务。
3. **随上游更新。** 社区 fork 跟随上游 `master`。打 RPM 前，先核对官方 Windows 发布版本、安装包 SHA‑256 和当前 Steam 游戏程序集摘要。匹配后用社区编译的插件组装 Payload、打包并在 Fedora 验收。

## 安装

1. 从社区 Releases 获取 RPM，用 `sudo dnf install ./文件名.rpm` 安装。
2. 退出游戏，在系统应用菜单搜索 `bpp`，打开 **BazaarPlusPlus Proton**。确认 Steam 游戏目录后点击「安装」。
3. 在 Steam 库打开《The Bazaar》的「属性 → 通用 → 启动选项」，加入下面一行。已有参数时合并设置，保留一处 `%command%`。

   ```text
   WINEDLLOVERRIDES="winhttp.dll=n,b" %command%
   ```

设置完成后，可以从 Steam 库或安装器启动游戏。主菜单出现「卡牌图鉴」即表示模组已加载。

4. 也可以通过启动器直接打开游戏

## 回放录屏

社区版用 Unity 的 D3D11 GPU 转换 NV12，再由 Fedora 主机的 FFmpeg 进行 H.264 硬件编码。需要能运行 `h264_nvenc` 的 Linux FFmpeg 和 NVIDIA 驱动。使用 **BazaarPlusPlus Proton → 启动游戏**，安装器会同时启动录制进程。成品按日期保存到 Linux 视频目录下的 `CombatReplayVideos`，默认是 `~/Videos/CombatReplayVideos`。普通回放无需 FFmpeg。

直接从 Steam 启动游戏时，可先在 Fedora 终端启动主机录制进程。

```sh
bppinstaller --proton-replay-host "/absolute/path/to/The Bazaar"
```

## 维护

本分支跟随上游 `master`。Maintainer承诺长期维护bpp的rpm适配，通过Dot定时汇总上游提交、桌面发布和 Steam 游戏适配状态，上游 Windows 或 macOS 发布新版时跟进适配。新的 Windows Payload 与当前 Steam 游戏版本匹配后，验收并发布 Fedora RPM。

[开发与验收](docs/development.md#fedora--steam-proton) · [RPM 打包与发布](bazaarplusplus-installer/docs/release.md#proton-prototype-rpm)

欢迎提交 DEB 等其他打包格式的 PR。贡献请遵循《The Bazaar》的 [Mod Policy](https://www.playthebazaar.com/mod-policy)。

## 许可证

[MIT](LICENSE)
