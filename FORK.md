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
| Windows x64 portable build workflow | added (manual trigger); baseline build of unmodified v1.7.2 confirmed working on an AMD RX 7900 XTX |
| Portable mode (settings in the app folder) | implemented, **not yet verified** on Windows |
| Own app identifier | `io.github.infolific.RapidRAWPortable` (separate from the official app) |

## Portable mode

If a file named `portable.ini` sits next to `RapidRAW.exe`, the app keeps everything it writes in that folder:

| Folder | Contents | Instead of |
|---|---|---|
| `data\` | settings, window state, AI models, LUTs, presets, albums, AI job list | `%APPDATA%\<identifier>` |
| `cache\` | thumbnails, AI denoise/upscale/mask caches, EXIF cache, video cache | `%LOCALAPPDATA%\<identifier>` |
| `logs\` | log files | `%LOCALAPPDATA%\<identifier>\logs` |
| `webview\` | WebView2 user data (`EBWebView`) | `%LOCALAPPDATA%\<identifier>` |

The build workflow puts `portable.ini` into the zip. Delete it and the app uses the normal AppData folders, like upstream.

How it works: `src-tauri/src/app/paths.rs` adds `portable_data_dir()`, `portable_config_dir()`, `portable_cache_dir()` and `portable_log_dir()`, which replace Tauri's `app_*_dir()` calls throughout `src-tauri/src`, and sets the WebView2 data folder on both windows. After an upstream merge, run `grep -rnE "app_(data|config|cache|log|local_data)_dir\(" src-tauri/src` and switch any new hits to the `portable_*` versions.

Still written outside the folder (known, not fixable without patching third-party plugins):

- An empty `.cookies` file in `%LOCALAPPDATA%\io.github.infolific.RapidRAWPortable\`, created on every start by the `tauri-plugin-http` plugin.
- `clerk-store` in `%APPDATA%\io.github.infolific.RapidRAWPortable\`, only if you sign in to RapidRAW Cloud.
- The Immich password, only if you set up Immich: it goes to Windows Credential Manager.
- System-level files that any app produces: GPU shader caches (`D3DSCache`, `AMD`), Windows `Temp`, certificate caches.
- Edit sidecars (`.rrdata`) are saved next to the photos, as in upstream.

## Differences from upstream

- Upstream's GitHub workflows (multi-platform CI, releases, lint, shader checks) were removed and replaced by a single manual Windows build: `.github/workflows/windows-portable.yml`.
- Portable mode (above): new file `src-tauri/src/app/paths.rs`, one-line changes at each storage call site, and the WebView2 data folder set at the two window-creation sites (`lib.rs`, `platform/viewer_window.rs`).
- App identifier changed to `io.github.infolific.RapidRAWPortable` in `src-tauri/tauri.conf.json`, so this build never shares settings with an installed official RapidRAW and both can run at the same time.
- A short note at the top of `README.md` and this file. `BUILDING.md` explains how to build and how to pull upstream updates.

## Known quirks

- The app checks the **official** RapidRAW releases for updates and may say a newer version is available. That refers to upstream, not this fork. Since v1.7.3 the check can be turned off in Settings → General.
- Because the identifier changed, settings from the official RapidRAW (or from the baseline build) are not carried over.
