# Roadmap

Status of the open-source hardening pass.

## Done

- [x] Portable data directory (`data/` next to the exe, fallback to `%APPDATA%\XiamuQuick`, override with `XQM_DATA_DIR`)
- [x] Native folder / file pickers (project root, add app, add single project)
- [x] Empty project root by default + onboarding instead of a hard-coded path
- [x] Model list fetching from the configured endpoint (`GET /models`)
- [x] First-run wizard (projects folder → DeepSeek → start)
- [x] Language switching (System / 中文 / English), detected from the Windows display language on first run
- [x] Concise UI copy, no assistant-style explanations
- [x] Project categories start empty for new users; the AI builds them from the user's own projects on first organize
- [x] AI output language follows the interface language
- [x] Model selection and wizard model fetching persist reliably
- [x] `ELECTRON_RUN_AS_NODE` sanitising so Electron apps launch correctly
- [x] Already-running apps are focused instead of re-launched
- [x] MIT license, contributor guide, issue template, CI build, portable packaging script

## Next

- [ ] Encrypt the API key with Windows DPAPI instead of storing plain text
- [ ] Cancel button for long AI jobs (project analysis is currently uninterruptible)
- [ ] Log file + "export diagnostics" in settings
- [ ] Dark mode (the `theme` setting exists but is unimplemented)
- [ ] NSIS installer (`cargo tauri build`) and signed releases
- [ ] Auto-update via the Tauri updater
- [ ] Localized category seeds (currently hard-coded Chinese names)
- [ ] Virtualised lists for very large libraries
