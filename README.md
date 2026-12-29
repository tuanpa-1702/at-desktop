<p align="center"><img src="docs/images/icon.png" width="112" alt="The AT Desktop icon"></p>
<h1 align="center">AT Desktop</h1>
<p align="center"><b>English</b> | <a href="README.vi.md">Tiếng Việt</a></p>
<p align="center">A status bar with a notch or a Dynamic Island, a dock, and Touch: an island with your day in it.<br>A light replacement for the Windows 11 taskbar. One file, about 40 MB of memory.</p>
<p align="center"><a href="https://github.com/tuanpa-1702/at-desktop/releases/latest"><b>Download</b></a> · <a href="CHANGELOG.md">What is new</a></p>

![The whole screen: the status bar, Touch open in the middle of it, and the dock](docs/images/screen-touch.png)

## At a glance

| The status bar and a full window | Control Center |
|---|---|
| ![A browser under the status bar, with all of its tabs in view](docs/images/screen-window.png) | ![Control Center below the status bar](docs/images/screen-quick.png) |
| **Start** | **A notification beside the dock** |
| ![Start, opened from the status bar](docs/images/screen-start.png) | ![The dock makes room for a notification](docs/images/screen-notice.png) |

## The status bar

New in 2.8.0. *Settings → Bar → Status bar* puts a bar at the top, as on a Mac, and leaves only the apps below. Windows that fill the screen begin under it, so nothing covers their tabs.

![The status bar from up close, with a notch and with a Dynamic Island](docs/images/status-bar.png)

- **Left:** Start, the app in front and the title of its window. A click on the name opens the menu of the app.
- **Middle:** Touch, as a notch or a Dynamic Island.
- **Right:** weather, keyboard language, sound, battery, network, search, Control Center and the date. Each opens what belongs to it. The wheel changes the volume.
- **Yours to arrange:** three sizes, its own opacity, a switch for every item. It hides for videos and games in full screen.

Without it Touch hangs from the edge by itself, and the bar below has the shape you like:

![The bar across the whole screen](docs/images/taskbar.png)

## Touch

At rest it shows the time, what plays or the timer. Point at it and it opens on its first page; move away and it closes. Choose a page from the row of tabs, or turn them with the wheel or two fingers on the touchpad, and switch off those you do not need. It is a notch in the edge, or a pill as on an iPhone.

![Touch, open on its first page](docs/images/touch-home.png)

![Touch as a Dynamic Island](docs/images/touch-island.png)

While nothing plays, a pair of eyes takes the place of the clock now and then, and looks after the pointer while it moves. After unlocking, Touch writes hello, or whatever you want it to say.

![The eyes, as usual and in red](docs/images/touch-eyes.png)

![The eyes look after the pointer and turn their head](docs/images/touch-look.png)

![Hello in one stroke, and a greeting in Vietnamese](docs/images/touch-hello.png)

| Music | Control Center |
|---|---|
| ![The cover, the song and a wavy progress line](docs/images/touch-music.png) | ![Volume, brightness, Wi-Fi, Bluetooth and more](docs/images/touch-control.png) |
| **Calendar, with Vietnamese lunar dates** | **Notes** |
| ![The appointments of a day and the month](docs/images/touch-calendar.png) | ![A list of notes and the one that is open](docs/images/touch-notes.png) |
| **Search** | **Clipboard** |
| ![Apps and files that fit what was typed](docs/images/touch-search.png) | ![What was copied, on cards](docs/images/touch-clips.png) |
| **System** | **Screen time** |
| ![Processor, memory, disk and network as lines](docs/images/touch-system.png) | ![A month of screen time and the apps used most](docs/images/touch-screen.png) |
| **Notifications** | **Weather** |
| ![Notifications with Do not disturb](docs/images/touch-alerts.png) | ![The temperature now and the next days](docs/images/touch-weather.png) |
| **Water** | **Focus** |
| ![How much was drunk today and in the last week](docs/images/touch-water.png) | ![A timer for focused work](docs/images/touch-focus.png) |

There are pages for to-dos, files, assistants and pictures for the desktop as well, and the first page has a side for work:

![The first page with focus, to-dos and system](docs/images/touch-work.png)

## The bar

![The dock: apps in the middle, the rest in the corners](docs/images/dock.png)

- **Three shapes:** one bar from edge to edge, whose parts can be resized by dragging the lines between them; a dock with the apps in the middle, as on a Mac; or islands side by side.
- **Even icons:** every app sits in a rounded square of the same size, as on a Mac.
- **Wave:** apps rise as the pointer passes over them, as high as you like.
- **Notifications** run by in one line, beside the dock or in the pill, and Windows can keep its own banners to itself.
- **Red frame** around an app that wants you. It goes when the app stops calling, or with a right click → *Mark as read*.
- **Several screens:** another screen shows the apps that are open on it, with weather, network, sound, battery and clock.
- **Bluetooth:** connect and disconnect headphones and speakers without the settings of Windows.
- **Start and search**, Alt+Tab, quick settings, calendar, to-dos, timers and what you copied.
- **16 languages**, light and dark.

| Start | Wi-Fi, sound and more |
|---|---|
| ![Start above the bar](docs/images/start.png) | ![Quick settings with network, Bluetooth, sound, brightness and volume](docs/images/quick.png) |
| **Appearance** | **Touch** |
| ![The appearance page of the settings](docs/images/settings.png) | ![The Touch page of the settings](docs/images/settings-touch.png) |

![Bluetooth devices with buttons, and the power menu](docs/images/bluetooth-power.png)

## Getting it

Download `ATDesktop-<version>.exe` from the [latest release](https://github.com/tuanpa-1702/at-desktop/releases/latest) and start it. It is one file and needs no administrator rights. *Settings → General → Install on this computer* copies it to your programs, with a shortcut in Start; the downloaded file is not needed after that.

```
ATDesktop.exe --try        beside the Windows taskbar, nothing is hidden
ATDesktop.exe              the real thing, in place of the Windows taskbar
ATDesktop.exe --install    copies it to your programs, with a shortcut
ATDesktop.exe --quit       ends it
ATDesktop.exe --restore    brings the Windows taskbar back
```

The file is not signed, so Windows may warn about it the first time. The release page has its SHA-256 sum.

Needs Windows 11 on x64. It has run on build 26300.

## Where to find things

| | |
|---|---|
| The status bar at the top, its size and what is on it | *Settings → Bar → Status bar* |
| How high the taskbar is | *Settings → Bar → Size of the taskbar* |
| Everything about Touch | *Settings → Touch* |
| A notch or a Dynamic Island | *Settings → Touch → Shape* |
| How much of the wallpaper shows through Touch | *Settings → Touch → Opacity* |
| Notifications only from AT Desktop, not from Windows too | *Settings → Notifications* |
| Music on the bar, or only on Touch | *Settings → Bar → Music on the bar* |
| Your own glass and goal for water | *Settings → Touch → Water* |
| Shadows below panels and the bar | *Settings → Appearance → Shadows* |
| The clock, the eyes or both on Touch | *Settings → Touch → Eyes* |
| What Touch says after unlocking | *Settings → Touch → Hello* |
| Which pages Touch has | *Settings → Touch → Pages on Touch* |
| Full width, dock or islands | *Settings → Bar → Shape of the bar* |
| A bar on every screen | *Settings → Bar → On every screen* |
| Tiles behind icons, their size, height of the wave | *Settings → Bar → Apps* |
| Corner rounding | *Settings → Appearance → Corner rounding* |

Settings live in `%LOCALAPPDATA%\Smooth`, shared with Smooth and T taskbar, so only one of them runs at a time.

## What it costs

Measured with version 2.1.2 on Windows 11 build 26300, Core i5-1335U, December 2026:

| | |
|---|---|
| Private memory after starting, two screens | **31 MB** |
| Processor while nothing is touched, one screen | about 0.2 % of one core |
| Program file | 3.6 MB, nothing beside it |

## Privacy

No telemetry, no account, and it does not look for updates. It only talks to the network for what you switch on, such as weather from [Open-Meteo](https://open-meteo.com).

## Building it

Get [Rust](https://rustup.rs) and the Visual Studio C++ build tools, or the `x86_64-pc-windows-gnu` toolchain with MinGW-w64.

```
cargo build --release -p smooth-shell
```

The program is then `target\release\ATDesktop.exe`. [docs/DESIGN.md](docs/DESIGN.md) explains how it works inside. The pictures here were drawn by the program itself, with made-up data: `ATDesktop.exe --render screen-touch out.png wall=picture.png`.

## Origin and licence

The arrangement of the pages of Touch follows [PixelPerch](https://github.com/Rover1218/PixelPerch) by Rover1218 (MIT); the code is our own.

AT Desktop continues T taskbar, a modified version of [Smooth 0.6.0](https://github.com/fursonek/smooth) by fursonek and contributors, who wrote most of it. What is different is listed in [CHANGELOG.md](CHANGELOG.md).

It is free software under the [GNU GPL, version 3](LICENSE), like the original. `motion`, `shapes` and `compose` are under MIT or Apache 2.0. Weather data by Open-Meteo, CC BY 4.0. An independent project, not affiliated with Microsoft.
