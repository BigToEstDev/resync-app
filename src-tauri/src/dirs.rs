//! Where the app keeps what it writes - not by the identifier: a debug build has its own data, the
//! webview's cache is one for both builds.
//!
//! Windows: `%APPDATA%\resync` (`resync-debug`), `%LOCALAPPDATA%\resync`; macOS, Linux - the same names in
//! their data folders.

use std::path::PathBuf;

use tauri::{AppHandle, Manager, Runtime};

/// The folder of the presets, the profiles, the settings and the baselines of a release build.
const DATA_DIR: &str = "resync";
/// The same of a debug build: what is tried out never touches the data of the installed app.
const DEBUG_DATA_DIR: &str = "resync-debug";
/// The folder of the webview's data - its cache and `localStorage`; one for both builds.
const WEBVIEW_DIR: &str = "resync";

#[derive(Debug, Clone)]
pub struct AppDirs {
    pub data: PathBuf,
    pub webview: PathBuf,
}

impl AppDirs {
    pub fn resolve<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Self> {
        let path = app.path();
        let data = if cfg!(debug_assertions) {
            DEBUG_DATA_DIR
        } else {
            DATA_DIR
        };
        Ok(Self {
            data: path.data_dir()?.join(data),
            webview: path.local_data_dir()?.join(WEBVIEW_DIR),
        })
    }
}
