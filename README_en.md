# BazaarPlusPlus · Linux / Steam Proton

[中文](README.md) · [Upstream BazaarPlusPlus](https://github.com/BazaarPlusPlus/BazaarPlusPlus) · [Community Releases](https://github.com/yceachan/BazaarPlusPlus/releases)

![Version](https://img.shields.io/badge/version-6.6.0-6dd9a0?style=flat-square)

This unofficial community fork packages BazaarPlusPlus for x86-64 Linux systems running *The Bazaar* through Steam Proton. It uses the upstream online services and [data upload policy](https://github.com/BazaarPlusPlus/BazaarPlusPlus/blob/master/README_en.md#features).

## Install

The native Linux installer searches the libraries of native, Flatpak and Snap Steam installations. It installs BepInEx and the community BPP plugin into the game directory. Steam Proton runs the game and its Windows mod.

Close the game and choose one x86-64 package from [Community Releases](https://github.com/yceachan/BazaarPlusPlus/releases). Substitute the downloaded filename in the commands below.

| Format | Installation and startup |
| --- | --- |
| Fedora RPM | Run `sudo dnf install ./filename.rpm` or upgrade with `sudo dnf upgrade ./filename.rpm`. |
| Debian 12 DEB | Run `sudo apt install ./filename.deb` to install or update. |
| AppImage | Run `chmod +x ./filename.AppImage`, then `./filename.AppImage`. If FUSE mounting fails, try `./filename.AppImage --appimage-extract-and-run`. |

For RPM and DEB, search for `bpp` in the application menu and open **BazaarPlusPlus Proton**. The AppImage starts the installer directly. Confirm the game directory and follow the prompts to install or update the mod.

Once the mod is installed, you can launch the game in either of these ways.

1. **From the BPP installer.** Select **Launch game** in **BazaarPlusPlus Proton**. If you see **Copy Steam launch options** on first use, apply the settings in step 2, then return to the installer and select **Launch game**.
2. **Directly from Steam.** In the Steam Library, open **The Bazaar → Properties → General → Launch Options** and add the line below. Merge it with any existing options and keep one `%command%`. After this one-time setup, you can launch the game directly from the Steam Library.

   ```text
   WINEDLLOVERRIDES="winhttp.dll=n,b" %command%
   ```

The **Card Collection** button on the game's main menu confirms the mod has loaded.

## Replay recording

Video export requires `ffmpeg` on the Linux host's `PATH` and hardware H.264 encoding. The recorder tries NVIDIA NVENC first, then VA-API on AMD or Intel. Set `BPP_VAAPI_DEVICE` to select a VA-API render device. Ordinary replay playback works without FFmpeg.

**Launch game** starts the recording host automatically. For direct Steam launches, see the [manual command and output directory](README.md#回放录屏).

## Maintenance

The community fork tracks [upstream releases](https://github.com/BazaarPlusPlus/BazaarPlusPlus/releases). [Community CI](https://github.com/yceachan/BazaarPlusPlus/actions/workflows/community-mod-checks.yml) tests the Linux installer and the Windows and macOS mods against the live game. The run summary lists snapshot availability by channel.

[Development and testing](docs/development.md#fedora--steam-proton) · [Linux packaging](bazaarplusplus-installer/docs/release.md#proton-community-packages) · [Cloudflare R2 CI setup (QR login branch, in Chinese)](https://github.com/yceachan/BazaarPlusPlus/blob/ededc6db46c22fdc13634902b04661a028b5a9e2/docs/fork-r2-ci.md)

Contributions follow *The Bazaar*'s [Mod Policy](https://www.playthebazaar.com/mod-policy).

## License

[MIT](LICENSE)
