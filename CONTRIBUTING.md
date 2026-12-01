# Contributing

Thanks for taking a look. A few ground rules keep this project easy to work on:

## Before you start

- This app targets **Windows 10/11 only**. Shortcut parsing, icon extraction, window focusing and autostart all use Win32 / PowerShell.
- Run `node node_modules/typescript/bin/tsc --noEmit` and `node node_modules/vite/bin/vite.js build` before opening a PR.
- Rust code should stay dependency-light: the backend intentionally avoids extra crates beyond `tauri`, `serde` and two official plugins.

## UI text

- The UI is written in Simplified Chinese and translated to English at runtime from `src/lib/en-map.json` (key = the Chinese source string).
- If you add a new user-visible string, add its English translation to `en-map.json` too, otherwise English users see Chinese.
- Dynamic strings (with numbers or names) go into the pattern table in `src/lib/i18n.ts`.

## Commits

Small, focused commits are preferred. If a change touches the UI, include a screenshot in the PR description.
