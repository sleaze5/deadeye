<div align="center">

<img src="assets/icon.svg" alt="Deadeye icon" width="96" height="96">

# Deadeye

A native Windows app that shows your own crosshair in the center of the monitor, above your game.

[![Latest release](https://img.shields.io/github/v/release/sleaze5/deadeye?include_prereleases&label=release)](https://github.com/sleaze5/deadeye/releases) [![CI](https://img.shields.io/github/actions/workflow/status/sleaze5/deadeye/ci.yml?branch=main&label=CI)](https://github.com/sleaze5/deadeye/actions/workflows/ci.yml) [![License](https://img.shields.io/github/license/sleaze5/deadeye)](LICENSE)

[All releases](https://github.com/sleaze5/deadeye/releases) | [Getting started](#getting-started) | [Building from source](#building-from-source)

</div>

## Features

- **Crosshair:** Change the color, length, thickness, gap, opacity, shape, and outline of the bars and the dot, with a preview that shows the exact pixels.
- **Profiles:** Save a crosshair for each game, and switch between them from the tray menu, the settings, or with a shortcut. Export them as JSON and import them on another computer.
- **Shortcuts:** Show or hide the crosshair, or select the next profile, without leaving the game.
- **Position:** Select a monitor, and move the crosshair by single pixels.
- **Saves itself:** Each change shows at once and is saved. Undo and Redo take it back or apply it again.
- **Light:** The crosshair is drawn once, then the app sleeps until you change something. The settings window is a process of its own, which ends when you close it.
- **Leaves the game alone:** The crosshair is a normal window. The app never reads or changes another process, needs no administrator rights, and makes no network requests.

## Getting started

1. Download `deadeye-<version>-amd64.exe` from the [latest release](https://github.com/sleaze5/deadeye/releases/latest) and run it. It needs no installer.
2. Design your crosshair in the settings window. It opens on the first start.
3. Click the tray icon to open the settings again, or right-click it to select a profile.

> [!IMPORTANT]
> Set your game to borderless or windowed mode. In exclusive fullscreen, Windows shows no other window above the game.

Requires Windows 10 version 1703 or later, or Windows 11, x64. The app saves its settings, profiles, and log in `%LOCALAPPDATA%\deadeye\`. It imports the profiles of version 1.0.0 on the first start.

## Building from source

Requirements:

- [Rust](https://rustup.rs). The repository pins the toolchain in `rust-toolchain.toml`, and rustup installs it on the first build.
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the **Desktop development with C++** workload, which includes the Windows SDK.

Build and run the app:

```sh
git clone https://github.com/sleaze5/deadeye.git
cd deadeye
cargo run --release
```

`cargo build --release` writes the executable to `target/release/deadeye.exe`. Run `cargo xtask` to see the development tasks.

## License

Deadeye is released under the [MIT License](LICENSE).

Copyright (c) 2026 sleaze

The app includes third-party crates, the [Geist](https://github.com/vercel/geist-font) font, and icons of [Lucide](https://lucide.dev), which keep their own licenses. See `THIRD_PARTY_LICENSES.txt` in each release.
