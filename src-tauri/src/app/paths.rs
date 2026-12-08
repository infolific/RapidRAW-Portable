//! RapidRAW-Portable: where the app keeps its files.
//!
//! If a file named `portable.ini` sits next to the executable, everything the
//! app writes goes into folders next to it:
//!
//! ```text
//! RapidRAW.exe
//! portable.ini
//! data\      settings, window state, AI models, LUTs, presets, albums ...
//! cache\     thumbnails, AI caches, EXIF cache, video cache ...
//! logs\      log files
//! webview\   WebView2 user data (EBWebView)
//! ```
//!
//! Without `portable.ini` every method returns exactly what Tauri's own path
//! resolver returns, so the app behaves like upstream RapidRAW.
//!
//! Use `app_handle.path().portable_data_dir()` (and friends) instead of
//! `app_data_dir()`, `app_config_dir()`, `app_cache_dir()` and `app_log_dir()`.

use std::path::PathBuf;
use std::sync::OnceLock;

use tauri::Runtime;
use tauri::path::PathResolver;

/// Name of the marker file that switches on portable mode.
pub const PORTABLE_MARKER: &str = "portable.ini";

/// The folder that holds the executable, if portable mode is on.
pub fn portable_root() -> Option<&'static PathBuf> {
    static ROOT: OnceLock<Option<PathBuf>> = OnceLock::new();
    ROOT.get_or_init(|| {
        let exe = std::env::current_exe().ok()?;
        let dir = exe.parent()?.to_path_buf();
        dir.join(PORTABLE_MARKER).is_file().then_some(dir)
    })
    .as_ref()
}

fn portable_subdir(name: &str) -> Option<PathBuf> {
    portable_root().map(|root| root.join(name))
}

/// The WebView2 user data folder to use, or `None` to keep Tauri's default.
pub fn webview_data_dir() -> Option<PathBuf> {
    portable_subdir("webview")
}

/// Points a new window's WebView2 data folder into the app folder in portable
/// mode. Every window must use the same folder, so call this for each one.
pub fn apply_webview_data_dir<'a, R: Runtime, M: tauri::Manager<R>>(
    builder: tauri::WebviewWindowBuilder<'a, R, M>,
) -> tauri::WebviewWindowBuilder<'a, R, M> {
    match webview_data_dir() {
        Some(dir) => builder.data_directory(dir),
        None => builder,
    }
}

pub trait PortablePaths {
    /// Like `app_data_dir()`, or `<app folder>\data` in portable mode.
    fn portable_data_dir(&self) -> tauri::Result<PathBuf>;
    /// Like `app_config_dir()`, or `<app folder>\data` in portable mode
    /// (on Windows the config and data folders are the same folder).
    fn portable_config_dir(&self) -> tauri::Result<PathBuf>;
    /// Like `app_cache_dir()`, or `<app folder>\cache` in portable mode.
    fn portable_cache_dir(&self) -> tauri::Result<PathBuf>;
    /// Like `app_log_dir()`, or `<app folder>\logs` in portable mode.
    fn portable_log_dir(&self) -> tauri::Result<PathBuf>;
}

impl<R: Runtime> PortablePaths for PathResolver<R> {
    fn portable_data_dir(&self) -> tauri::Result<PathBuf> {
        portable_subdir("data").map_or_else(|| self.app_data_dir(), Ok)
    }

    fn portable_config_dir(&self) -> tauri::Result<PathBuf> {
        portable_subdir("data").map_or_else(|| self.app_config_dir(), Ok)
    }

    fn portable_cache_dir(&self) -> tauri::Result<PathBuf> {
        portable_subdir("cache").map_or_else(|| self.app_cache_dir(), Ok)
    }

    fn portable_log_dir(&self) -> tauri::Result<PathBuf> {
        portable_subdir("logs").map_or_else(|| self.app_log_dir(), Ok)
    }
}
