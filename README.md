# Xiamu Quick Manager

**English** · [简体中文](README.zh-CN.md)

[![build](https://github.com/AmireuxGX/xiamu-quick-manager/actions/workflows/build.yml/badge.svg)](https://github.com/AmireuxGX/xiamu-quick-manager/actions/workflows/build.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0078D6.svg)](#requirements)
[![Release](https://img.shields.io/badge/release-v0.2.0-0A84FF.svg)](../../releases)

A Windows desktop launcher that keeps your apps and projects in one place, sorted by how often you use them — with an optional AI steward that identifies apps, reads projects and writes summaries.

![Overview](docs/screenshot-overview.png)

## Why

Desktop shortcuts scatter across the desktop, the Start menu and several folders, and project folders are impossible to tell apart by name alone. This app scans both, groups them, ranks them by real usage, and lets an AI read the directory structure and a few source files to explain what each project actually is.

## Features

### Apps
- Scans Start Menu (user + all users) and Desktop shortcuts, resolves the real executable and its arguments, extracts icons.
- Tracks launches and sorts by `count × time decay`, so frequent apps float up without old counts dominating.
- Clicking an app that is already running brings its existing window to the front instead of launching a duplicate.
- Groups: Social, Browsing, Network & Proxy, AI & Dev, Security, Productivity, Media, Games, System, Other — all editable and creatable.
- Drag an `.exe` in to add it; right-click for launch, pin, group, rename, reveal, hide, remove.

### Search
- Name, full pinyin, **pinyin initials** (`kk` → 夸克浏览器), path, project tags, one-line summaries, tech stack and category.
- Results tell you *why* they matched (`#tag`, summary, tech, category).
- Right-click a result for the app/project actions.

### Projects
- Pick a folder; the app fingerprints every subfolder (Tauri / Node / React / Python / Godot / C# / static site / assets).
- Deep analysis feeds the model the two-level directory tree, file-type histogram, git remote, README excerpt and up to three source snippets, so the summary says what the project *does*, not "suspected AI project".
- Generate or refresh a `README.md` for projects that lack one; hand-written READMEs are never overwritten.

### AI steward
- Proposes category changes for unknown apps; when unsure it looks the app up on the web and marks the suggestion as web-verified.
- Can also review your category structure (merge / rename / delete / create).
- **Nothing changes without confirmation** — every proposal is a card you accept, edit or dismiss, and dismissed ones are not proposed again.
- AI-written categories, summaries and generated READMEs follow the interface language: Chinese UI → Chinese text, English UI → English text.

### Local first
- Everything lives in a local JSON file next to the executable (or `%APPDATA%\XiamuQuick` when that folder is read-only).
- The only network calls go to the OpenAI-compatible endpoint you configure.

## Install

1. Download `XiamuQuick-windows-x64.zip` from [Releases](../../releases) and extract it anywhere.
2. Run `XiamuQuick.exe`. No installer, no admin rights.
3. Windows 11 ships WebView2; on Windows 10 install the [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) once if the window is blank.

First launch opens a three-step wizard: projects folder → DeepSeek key (optional) → done. The interface language follows your Windows display language and can be switched in **Settings → Language**.

![First run](docs/screenshot-wizard.png)

| Apps | Settings |
| --- | --- |
| ![Apps](docs/screenshot-apps.png) | ![Settings](docs/screenshot-settings.png) |

## Requirements

- Windows 10/11 x64
- WebView2 Runtime
- For development: Node.js 20+, pnpm, Rust 1.77+, MSVC build tools

## Usage

- `Alt+Q` shows/hides the window (falls back to `Ctrl+Alt+Space` when taken).
- `Ctrl+K` focuses search, `Ctrl+1…4` switches tabs.
- Closing the window keeps the app in the tray.
- Everything AI-related is optional: with no API key the app still scans, groups, searches and launches.

## Privacy

- The API key is stored in the local data file and only sent to the endpoint you configure.
- AI requests contain: app names and install paths; project folder trees, file-type counts, git remotes, README excerpts and up to three short source snippets.
- Whole files, `.env`, key and certificate files are never uploaded.

## Build from source

```powershell
pnpm install
node node_modules/vite/bin/vite.js build       # frontend -> dist/
cd src-tauri
cargo build --release                          # -> target/release/xiamu_quick_manager.exe
cd ..
./scripts/package.ps1                          # portable zip in dist-portable/
```

`install.ps1` copies the exe to `%LOCALAPPDATA%\Programs\XiamuQuick` and creates shortcuts; pass `-Target` to change the location.

> pnpm 11 blocks unapproved build scripts, so the frontend is built by calling Vite directly instead of `pnpm run`.

## Project layout

```
src/                 React UI (views, components, i18n)
src-tauri/src/       Rust backend (scanning, storage, AI, tray, autostart)
src-tauri/resources/ PowerShell helpers (shortcut scan, DeepSeek calls, pickers)
scripts/             packaging
```

## Roadmap

See [ROADMAP.md](ROADMAP.md). Contributions are welcome — read [CONTRIBUTING.md](CONTRIBUTING.md) first.

## License

[MIT](LICENSE)
