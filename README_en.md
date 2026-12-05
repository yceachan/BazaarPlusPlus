# BazaarPlusPlus · Fedora / Steam Proton

[中文](README.md) · [Upstream BazaarPlusPlus](https://github.com/BazaarPlusPlus/BazaarPlusPlus) · [Community Releases](https://github.com/yceachan/BazaarPlusPlus/releases)

![Version](https://img.shields.io/badge/version-6.5.1-6dd9a0?style=flat-square)

This community fork maintains an x86-64 Fedora RPM for running *The Bazaar* through Steam Proton. It uses the upstream mod, online services, and [data upload policy](https://github.com/BazaarPlusPlus/BazaarPlusPlus/blob/master/README_en.md#features).

## Linux port

The Tauri installer runs natively on Fedora. Steam Proton runs the game and its Windows mod. The installer finds the Steam library and installs the upstream Windows Payload, including BepInEx, the BPP plugin, and its dependencies. The Steam launch option below allows Proton to load the bundled `winhttp.dll`.

The fork checks the upstream Windows release version, installer SHA-256, and current Steam game assemblies before extracting the Payload and building the RPM. Testing on Fedora covers installation and Proton launch. Features that use Windows APIs, such as replay recording, need separate checks.

## Install

1. Download the RPM from Community Releases and install it with `sudo dnf install ./filename.rpm`.
2. Close the game, search for `bpp` in the application menu, and open **BazaarPlusPlus Proton**. Confirm the Steam game directory and select **Install**.
3. In the Steam Library, open **The Bazaar → Properties → General → Launch Options** and add the line below. Merge it with any existing options and keep one `%command%`.

   ```text
   WINEDLLOVERRIDES="winhttp.dll=n,b" %command%
   ```

Launch from the Steam Library or from the installer. The **Card Collection** button on the game's main menu confirms the mod has loaded.

## Maintenance

The community branch follows upstream `master`. Maintainers review upstream commits, desktop releases, and Steam game compatibility every Friday evening and check each new Windows or macOS release for compatibility changes. Dot is planned to deliver the weekly digest and release reminders. When a new Windows Payload matches the current Steam game version, maintainers test and publish a Fedora RPM.

[Development and testing](docs/development.md#fedora--steam-proton) · [RPM packaging and release](bazaarplusplus-installer/docs/release.md#proton-prototype-rpm)

PRs for DEB and other package formats are welcome. Contributions follow *The Bazaar*'s [Mod Policy](https://www.playthebazaar.com/mod-policy).

## License

[MIT](LICENSE)
