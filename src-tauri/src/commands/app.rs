//! What the app tells of itself in the settings, "About": its build and where it lives. The addresses are those
//! of `Cargo.toml` (`repository`, `homepage`) - public, the same for every build.

use serde::Serialize;
use tauri::{AppHandle, Runtime};

/// Where to write about the app.
const CONTACT_EMAIL: &str = "bigtoestdev@gmail.com";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    /// The version of the build - the one of `tauri.conf.json`, as the installer shows it.
    pub version: String,
    /// A debug build, not one for a release.
    pub debug: bool,
    /// The public repository of the app.
    pub repo_url: String,
    /// The site of the app.
    pub site_url: String,
    pub contact_email: String,
}

impl AppInfo {
    fn of(version: String) -> Self {
        Self {
            version,
            debug: cfg!(debug_assertions),
            repo_url: env!("CARGO_PKG_REPOSITORY").to_owned(),
            site_url: env!("CARGO_PKG_HOMEPAGE").to_owned(),
            contact_email: CONTACT_EMAIL.to_owned(),
        }
    }
}

#[tauri::command]
pub fn app_info<R: Runtime>(app: AppHandle<R>) -> AppInfo {
    AppInfo::of(app.package_info().version.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_addresses_are_those_of_the_manifest() {
        let info = AppInfo::of("1.2.3".to_owned());
        assert_eq!(info.version, "1.2.3");
        assert_eq!(info.repo_url, "https://github.com/BigToEstDev/resync-app");
        assert_eq!(info.site_url, "https://bigtoestdev.github.io/resync");
        assert_eq!(info.debug, cfg!(debug_assertions));
    }
}
