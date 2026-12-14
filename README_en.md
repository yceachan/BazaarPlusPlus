# BazaarPlusPlus · Linux / Steam Proton

[中文](README.md) · [Upstream BazaarPlusPlus](https://github.com/BazaarPlusPlus/BazaarPlusPlus) · [Community Releases](https://github.com/yceachan/BazaarPlusPlus/releases)

![Version](https://img.shields.io/badge/version-6.6.0-6dd9a0?style=flat-square)

This unofficial community fork packages BazaarPlusPlus for x86-64 Linux systems running *The Bazaar* through Steam Proton. It uses the upstream online services and [data upload policy](https://github.com/BazaarPlusPlus/BazaarPlusPlus/blob/master/README_en.md#features).

## Linux port

The Tauri installer runs natively on Linux. Steam Proton runs the game and its Windows mod. The installer finds the Steam library and installs the community BPP plugin with the upstream Windows BepInEx and dependencies.

The fork checks the upstream Windows release version, installer SHA-256, and current Steam game assemblies before assembling the community Payload and building the community packages.

## Install

1. Download your package from [Community Releases](https://github.com/yceachan/BazaarPlusPlus/releases/latest).
   - Fedora x86_64 (RPM) uses `sudo dnf install ./filename.rpm`. To update a previously installed RPM, use `sudo dnf upgrade ./filename.rpm`.
   - Debian 12 amd64 (DEB) uses `sudo apt install ./filename.deb`.
   - Other Linux (AppImage) — download `*.AppImage`, make executable (`chmod +x ./filename.AppImage`), and run directly without installation; works on any Linux system.
2. Close the game, search for `bpp` in the application menu, and open **BazaarPlusPlus Proton**. Confirm the Steam game directory and follow the installer prompts to install or update the mod.

Once the mod is installed, you can launch the game in either of these ways.

1. **From the BPP installer.** Select **Launch game** in **BazaarPlusPlus Proton**. If you see **Copy Steam launch options** on first use, apply the settings in step 2, then return to the installer and select **Launch game**.
2. **Directly from Steam.** In the Steam Library, open **The Bazaar → Properties → General → Launch Options** and add the line below. Merge it with any existing options and keep one `%command%`. After this one-time setup, you can launch the game directly from the Steam Library.

   ```text
   WINEDLLOVERRIDES="winhttp.dll=n,b" %command%
   ```

The **Card Collection** button on the game's main menu confirms the mod has loaded.

> We validated 6.5.1-r2 on a Fedora 44 host. We built and checked the RPM directly on Fedora. For the DEB, we used Bubblewrap (`bwrap`) to build, install, and check command-line startup in a Debian 12 userspace. We tested in-game replay recording under Steam Proton on Fedora.

## Replay recording

See the [Proton replay recording setup](README.md#回放录屏) for the host FFmpeg requirement and output directory.

## Maintenance

The community branch follows upstream `master`. Maintainers review upstream commits, desktop releases, and Steam game compatibility every Friday evening and check each new Windows or macOS release for compatibility changes. Dot is planned to deliver the weekly digest and release reminders. When a new Windows Payload matches the current Steam game version, maintainers verify and publish the community packages.

[Development and testing](docs/development.md#fedora--steam-proton) · [RPM and DEB packaging](bazaarplusplus-installer/docs/release.md#proton-community-packages)

Contributions follow *The Bazaar*'s [Mod Policy](https://www.playthebazaar.com/mod-policy).

## License

[MIT](LICENSE)
