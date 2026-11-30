<div align="center">
  <img src="src-tauri/icons/mark.svg" alt="Fly Island logo" width="96" height="96">

  <h1>Fly Island</h1>

  <p>English · <a href="README.md">中文</a></p>

  <p>A Windows desktop productivity app that brings tasks, clipboard history, music, AI status, quick translation, and notifications to the top of your screen.</p>

  <p>
    <a href="https://island.flyliu.org/">Live Preview</a>
    ·
    <a href="https://github.com/Happier-X/fly-island/releases/latest">Download Release</a>
    ·
    <a href="https://github.com/Happier-X/fly-island/issues">Report an Issue</a>
    ·
    <a href="#community">Community</a>
  </p>

  <p>
    <img alt="Version" src="https://img.shields.io/github/v/release/Happier-X/fly-island?label=version">
    <img alt="Platform" src="https://img.shields.io/badge/platform-Windows-0078D4">
    <img alt="NSH" src="https://img.shields.io/badge/NSH-0.7.2-4B8BBE">
    <img alt="Rust" src="https://img.shields.io/badge/Rust-2021-DEA584">
  </p>
</div>

> This repository is a GPL-3.0 fork of [flyl1u/fly-island](https://github.com/flyl1u/fly-island) that adds the screenshot toolkit from [AirSnip](https://github.com/bd-dxg/airsnip) on top of v3.0.3: region capture and annotation, scrolling capture, OCR and pinned images, all configurable from Settings.

## What is this?

FocuSD Island is a Windows desktop productivity app. Its floating island brings together clipboard history, a file shelf, quick translation, peripheral battery levels, media controls, and message notifications.

It runs as a lightweight, borderless, always-on-top floating island. Expand it when you need information, then return to the compact state and keep working.

## Why I built this

During everyday work and study, I often write Todo Lists in Obsidian, open music to block out noise, use translation websites, and copy or paste code, passwords, and document snippets.

Switching between all those windows reduces efficiency and makes it easier to lose focus. I wanted to bring these frequent actions into one lightweight place.

I thought of the iPhone's Dynamic Island, which gathers notifications, timers, media controls, and other information into a small island, shortening the path for us to get information. Thus, fly-island was born.

## Features

FocuSD brings frequent actions from separate windows into one compact island:

- **Text and image clipboard history**: search copied content and copy an item back to the clipboard. Configure image capture, history size, and the global shortcut.
- **File shelf**: drop files on the island to keep them handy; entries are stored as absolute paths and are never copied, and pinned items come first.
- **Music and system audio**: control the Windows media session with previous, play/pause, and next actions; a live waveform reflects audio activity, and lyrics sources are configurable.
- **AI event hints**: when Codex or Claude Code starts, finishes, or needs attention, the collapsed island shows a hint instead of taking over a panel.
- **Peripheral battery levels**: read percentages reported by Bluetooth LE, HID, and Logitech receivers. The laptop's own battery is not read.
- **DeepSeek quick translation**: open a separate translation window with a global shortcut, auto-detect Chinese/English or choose a direction, paste the latest clipboard text, and copy the result.
- **QQ, WeChat, and QQ Mail**: switch between QQ, WeChat, and Mail from one row of brand tabs, with source actions alongside them. Review the latest 20 QQ notifications or emails, and open email bodies inside the island before returning to the list.
- **Settings window**: ten categories (general, appearance, music, translation, clipboard, screenshot, launcher, messages, notifications, about) cover launch at startup, shortcuts, folders, and credentials.

Clipboard history, the file shelf, and app preferences stay on the device. WeChat reminders do not read chat text, sender names, or exact unread counts. QQ notifications stay in memory for the current run; QQ Mail syncs only headers in the background and reads bodies on demand into memory. It does not download attachments, load remote images, or change read status.

## Getting started

Expand the island to switch between clipboard, file shelf, translation, music, battery, and messages; the dots in the island header are the page switcher. The settings button opens a separate window.

### Feature setup

- **QQ and WeChat reminders** are enabled by default. QQ needs Windows notification access, and QQ must be signed in with system notifications enabled. WeChat must be running and issue a taskbar-attention request. Pause either source in **Settings → Notifications** or from the message panel. See the [QQ notification guide (Chinese)](docs/qq-notification-compatibility.md) and [WeChat reminder guide (Chinese)](docs/wechat-reminder-compatibility.md).

- **QQ Mail** connects from the message panel. Enable IMAP in QQ Mail settings, generate an authorization code, then enter your `@qq.com` address and that code (not your QQ login password). The code is stored in Windows Credential Manager. You can refresh, pause receiving, or disconnect to delete the code. Initial sync does not replay old mail. See the [QQ Mail setup guide (Chinese)](docs/mail.md).

- **Quick translation** opens with **Alt+C** by default. Add a DeepSeek API key in the translator settings; it is stored in Windows Credential Manager. Text is sent to the DeepSeek API when you request a translation. Choose automatic detection or a direction, and press **Tab** in the input to paste the latest clipboard text.

- **Cindy notifications**: when Cindy finishes a task, waits on your answer, completes a scheduled or background run, or fails, the collapsed island shows a count, and a click brings [Cindy](https://cindy.app/) to the front. It only reads Cindy's own local database: no hooks, nothing changed in Cindy. See the [Cindy notifications guide (Chinese)](docs/cindy-notifications.md).

- **Clipboard history** captures text and, when enabled, images. Search, favorite, annotate, and copy entries from the clipboard panel. Configure capture settings, history limit, and global shortcut in Settings.

### Tech stack

- NSH 0.7.2 for the Windows desktop shell, layout, and rendering (pure Rust, no web front end, no JS runtime)
- Rust for windows, tray, shortcuts, clipboard, media, and file capabilities
- `nsh/host`: a host with its own Win32 message loop that handles DPI, drag and drop, edge snapping, and screenshot integration

## Community

Join the **fly-island user group on WeChat** to discuss the app, report problems, and share suggestions. Scan the QR code below with WeChat to join.

<p align="center">
  <img src="docs/assets/wechat-community.jpg" alt="QR code for the fly-island WeChat user group" width="360">
</p>

The QR code expires; the current image says it is **valid before November 18**. If it has expired, please [open an issue](https://github.com/Happier-X/fly-island/issues) to request an update.

## Development and build

### Build from source

You need Windows 10/11, Rust with the pinned toolchain, the x64 MSVC target, Visual Studio C++ Build Tools, and the NSH CLI 0.7.2.

```powershell
git clone https://github.com/Happier-X/fly-island.git
cd fly-island
nsh run nsh
```

Run tests and checks:

```powershell
cargo test -p nsh
cargo clippy -p nsh -p focusd-island-host
```

### Build a release

```powershell
pwsh -NoProfile -File nsh/scripts/package.ps1
```

The output lands in `nsh/.package/dist-VERSION/`: a portable zip, the Inno Setup installer, and `SHA256SUMS.txt`. The real program entry point is the `focusd-island-host.exe` built from `nsh/host/src/main.rs`; do not ship the default runner `nsh package` produces.

You can also download the latest Windows x64 installers from [GitHub Releases](https://github.com/Happier-X/fly-island/releases/latest).

Packaging, signing, and the update manifests (the `latest.json` bridge for Tauri 3.6.x and `nsh-update.json` for NSH) are documented in [docs/architecture/nsh-release.md](docs/architecture/nsh-release.md).

## Contributors

Thanks to [@TixXin](https://github.com/TixXin) for the modular architecture and implementation in [PR #36](https://github.com/flyl1u/fly-island/pull/36). The local refactor adapts and reuses parts of that work on the current main branch; see the [provenance and validation notes](docs/architecture/refactor-plan.md).

## License

This project is licensed under the [GPL-3.0-only License](LICENSE). Releases up to v3.0.3 were MIT; the original notice is kept in [NOTICE](NOTICE).

The screenshot feature comes from [AirSnip](https://github.com/bd-dxg/airsnip), vendored under `crates/airsnip/` and also GPL-3.0-only. Third-party dependencies and bundled assets retain their respective licenses. See the [font notices](src/assets/fonts/README.md) for bundled fonts.

## Star History

<a href="https://www.star-history.com/?repos=Happier-X%2Ffly-island&type=date&legend=top-left">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=Happier-X/fly-island&type=date&theme=dark&legend=top-left" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=Happier-X/fly-island&type=date&theme=light&legend=top-left" />
    <img alt="Star History Chart" src="https://api.star-history.com/chart?repos=Happier-X/fly-island&type=date&theme=light&legend=top-left" />
  </picture>
</a>
