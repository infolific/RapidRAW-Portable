# RapidRAW-Portable

A Windows-only fork of [RapidRAW](https://github.com/CyberTimon/RapidRAW) by Timon Käch, built as a portable editor that runs from a single folder.

All credit for RapidRAW itself goes to the original author and contributors. This fork is licensed under the same GNU AGPL-3.0 as the original (see `LICENSE`).

## Goals

- **Portable:** run from a folder and keep all settings, models, caches and logs inside that folder. System-level dependencies (GPU drivers, the Windows WebView2 runtime) are still expected to be installed.
- **Editing only:** photo management is handled by a separate DAM. The library features stay in the code but aren't a focus.
- **Nothing else planned:** no other features are planned until portable mode works.

## Status

| Item | State |
|---|---|
| Based on | upstream `v1.7.3` |
| Windows x64 portable build workflow | added (manual trigger) |
| Portable mode (settings in the app folder) | **not yet**: the app still uses `%APPDATA%` / `%LOCALAPPDATA%` |
| Own app identifier | not yet: shares `io.github.CyberTimon.RapidRAW` with the official app |

## Differences from upstream

- Upstream's GitHub workflows (multi-platform CI, releases, lint, shader checks) were removed and replaced by a single manual Windows build: `.github/workflows/windows-portable.yml`.
- A short note at the top of `README.md` and this file. `BUILDING.md` explains how to build and how to pull upstream updates.

## Known quirks

- The app checks the **official** RapidRAW releases for updates and may say a newer version is available. That refers to upstream, not this fork. Since v1.7.3 the check can be turned off in Settings → General.
- Until portable mode exists, this build and an installed official RapidRAW share the same settings folder.
