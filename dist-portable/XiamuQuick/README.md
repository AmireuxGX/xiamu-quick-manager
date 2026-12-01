# Xiamu Quick Manager · 夏木快捷管理器

A Windows desktop launcher that keeps your apps and projects in one place, sorted by how often you use them, with an optional AI steward that identifies apps, reads projects and writes summaries.

> Windows only. Requires Microsoft Edge WebView2 Runtime (preinstalled on Windows 11; on Windows 10 install it once from Microsoft).

![overview](docs/screenshot-overview.png)

## Features

- **Apps** — scans Start Menu and Desktop shortcuts, resolves real executables, extracts icons, groups them, and tracks how often you launch them. Clicking an app that is already running brings its existing window to front.
- **Search** — name, full pinyin, pinyin initials (`kk` → 夸克), path, project tags, one-line summaries, tech stack and category.
- **Projects** — scans a folder you pick, fingerprints each project (Tauri / Node / Python / Godot / C# …), and can read directory trees, git remotes and a few source snippets to describe what each project actually is.
- **AI steward** — proposes category changes for unknown apps (with web lookup when unsure); every change needs your confirmation. Can also review and restructure categories (merge / rename / delete / create).
- **Local first** — everything is stored in a JSON file on your machine. The only network calls go to the OpenAI-compatible endpoint you configure.

## First run

1. The app opens a 3-step wizard: pick a projects folder → configure DeepSeek (optional) → start.
2. Language follows your Windows display language. You can switch it later in **Settings → Language** (requires a reload).
3. Press `Alt+Q` (falls back to `Ctrl+Alt+Space` if taken) to show or hide the window.

## Requirements

- Windows 10/11 x64
- WebView2 Runtime (check: `Get-ItemProperty "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"`)
- For development: Node.js 20+, pnpm, Rust 1.77+, and the MSVC build tools

## Build

```powershell
pnpm install
node node_modules/vite/bin/vite.js build       # frontend -> dist/
cd src-tauri
cargo build --release                          # -> target/release/xiamu_quick_manager.exe
cd ..
./install.ps1                                  # copies the exe and creates shortcuts
```

`install.ps1` defaults to `%LOCALAPPDATA%\Programs\XiamuQuick`; pass `-Target` to change it.

> pnpm 11 refuses to run scripts when `esbuild` build scripts are not approved, so the frontend is built by calling Vite directly instead of `pnpm run`.

## Data & privacy

- Data lives next to the executable (`data/`). If that folder is read-only (e.g. installed under Program Files), the app falls back to `%APPDATA%\XiamuQuick`. Override with `XQM_DATA_DIR`.
- The API key is stored in that local file and only sent to the endpoint you configure.
- When the AI features run, the app sends: app names and install paths, project folder trees, file-type counts, git remote URLs, README excerpts and up to three short source snippets. It never uploads whole files or `.env` / key files.
- Long-running AI jobs can be cancelled from the UI.

## Project layout

```
src/                 React UI (views, components, i18n)
src-tauri/src/       Rust backend (scanning, storage, AI, tray, autostart)
src-tauri/resources/ PowerShell helpers (shortcut scan, DeepSeek calls, file pickers)
```

## License

MIT
