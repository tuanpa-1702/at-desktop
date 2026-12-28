<p align="center"><img src="docs/images/icon.png" width="112" alt="The T taskbar icon"></p>
<h1 align="center">T taskbar</h1>
<p align="center"><b>English</b> | <a href="README.vi.md">Tiếng Việt</a></p>
<p align="center">A light replacement for the Windows 11 taskbar: edge to edge, every icon in the same rounded tile, and parts you can resize.</p>
<p align="center"><a href="https://github.com/tuanpa-1702/t-taskbar/releases/latest"><b>Download</b></a> · <a href="CHANGELOG.md">What is new</a></p>

![The bar across the whole screen](docs/images/taskbar.png)

![The apps, each in a tile of the same size](docs/images/taskbar-apps.png)

![Memory, processor, weather, network, sound, battery and clock](docs/images/taskbar-status.png)

## What it does

- **One bar from edge to edge**, with a line between its parts. Drag a line to change the widths; they are kept separately for the main screen and the others.
- **Even icons:** every app sits in a rounded square of the same size, as on a Mac.
- **Corner rounding** for each kind of element, from square to fully round.
- **Wave:** apps rise as the pointer passes over them, as high as you like.
- **Red frame** around an app that wants you. It goes when the app stops calling, or with a right click → *Mark as read*.
- **Several screens:** another screen shows the apps that are open on it, from the left, with weather, network, sound, battery and clock.
- **Start and search**, Alt+Tab, quick settings, a music player, calendar, to-dos, timers and what you copied.
- **16 languages.**

| Start | Wi-Fi, sound and more |
|---|---|
| ![Start above the bar](docs/images/start.png) | ![Quick settings with network, Bluetooth, sound, brightness and volume](docs/images/quick.png) |

| Options | Appearance |
|---|---|
| ![The menu of a right click](docs/images/menu.png) | ![The appearance page with the sliders for the corners](docs/images/settings.png) |

## What it costs

Version 1.0.0 on Windows 11 build 26300, Core i5-1335U, two screens (1920×1200 and 1920×1080), December 2026:

| | |
|---|---|
| Memory after starting, as Task Manager shows it | **28 MB** |
| Memory after ten minutes with panels opened | about 41 MB |
| Processor while nothing is touched | about 1.1 % of one core |
| Program file | 3.3 MB, nothing beside it |

## Getting it

Download `Ttaskbar.exe` from the [latest release](https://github.com/tuanpa-1702/t-taskbar/releases/latest). It is one file and needs no administrator rights.

```
Ttaskbar.exe --try        beside the Windows taskbar, nothing is hidden
Ttaskbar.exe              the real thing, in place of the Windows taskbar
Ttaskbar.exe --install    copies it to your programs, with a shortcut
Ttaskbar.exe --quit       ends it
Ttaskbar.exe --restore    brings the Windows taskbar back
```

The file is not signed, so Windows may warn about it the first time. The release page has its SHA-256 sum.

Needs Windows 11 on x64. It has run on build 26300.

## Where to find things

| | |
|---|---|
| One bar from edge to edge | *Settings → Bar → Full width* |
| A bar on every screen | *Settings → Bar → On every screen* |
| Tiles behind icons, and their size | *Settings → Bar → Apps* |
| Corner rounding | *Settings → Appearance → Corner rounding* |
| Height of the wave | *Settings → Bar → Apps → Wave height* |

Settings live in `%LOCALAPPDATA%\Smooth`, shared with Smooth, so only one of the two runs at a time.

## Building it

Get [Rust](https://rustup.rs) and the Visual Studio C++ build tools, or the `x86_64-pc-windows-gnu` toolchain with MinGW-w64.

```
cargo build --release -p smooth-shell
```

The program is then `target\release\Ttaskbar.exe`. [docs/DESIGN.md](docs/DESIGN.md), written for Smooth, explains how it works inside.

## Privacy

No telemetry, no account, and it does not look for updates. It only talks to the network for what you switch on, such as weather from [Open-Meteo](https://open-meteo.com).

## Origin and licence

T taskbar is a modified version of [Smooth 0.6.0](https://github.com/fursonek/smooth) by fursonek and contributors, who wrote most of it. What is different is listed in [CHANGELOG.md](CHANGELOG.md).

It is free software under the [GNU GPL, version 3](LICENSE), like the original. `motion`, `shapes` and `compose` are under MIT or Apache 2.0. Weather data by Open-Meteo, CC BY 4.0. An independent project, not affiliated with Microsoft.
