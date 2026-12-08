# Building RapidRAW-Portable

## Build online (GitHub Actions)

1. Open the repository's **Actions** tab.
2. Select **Windows portable build** in the list on the left.
3. Click **Run workflow** → **Run workflow**.
4. Wait for the run to finish. The first build takes the longest (often 30–60 minutes); later builds reuse a cache.
5. Open the finished run and download the artifact named `RapidRAW-Portable_v<version>_<commit>_windows_x64` at the bottom of the page.

Artifacts are kept for 14 days. The download is a zip containing a folder:

```
RapidRAW-Portable_v1.7.3_xxxxxxx_windows_x64\
  RapidRAW.exe
  resources\        (onnxruntime.dll, FFmpeg, film LUTs, licenses)
  lensfun_db\       (lens correction profiles)
  LICENSE
  FORK.md
```

Extract it anywhere and run `RapidRAW.exe`. It needs current GPU drivers and the WebView2 runtime (included with Windows 10/11).

Builds never start on their own. Pushing code does not trigger them; only the **Run workflow** button does.

## Build locally (optional)

Install once: Visual Studio 2022 Build Tools with **Desktop development with C++**, Rust (rustup), Node.js 22 LTS and Git. Then, from a short path such as `C:\dev`:

```powershell
git clone https://github.com/infolific/RapidRAW-Portable.git
cd RapidRAW-Portable
npm ci
npm start                              # development run, to test
npm run tauri build -- --no-bundle     # release build, no installer
```

The program is written to `src-tauri\target\release\RapidRAW.exe`. Copy it, plus `src-tauri\resources` and `src-tauri\lensfun_db`, into a folder of your choosing.

## Pulling in upstream updates

This repository keeps RapidRAW's full history, so new upstream releases can be merged:

```powershell
git remote add upstream https://github.com/CyberTimon/RapidRAW.git   # first time only
git fetch upstream --tags
git merge v1.8.0        # use the release tag you want
```

Upstream's workflow files will reappear as merge conflicts or new files under `.github/workflows/`. Delete them again and keep only `windows-portable.yml`; otherwise they may start running on every push.
