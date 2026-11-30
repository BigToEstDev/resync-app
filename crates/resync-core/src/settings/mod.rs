//! The settings of the app: how it looks and speaks, how it syncs by default. One file; a missing or
//! broken one is the defaults.

mod migration;

use std::io;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::filter::FilterRules;
use crate::json_file;
use crate::sync::{DeletionMode, VersionNaming};

/// The version of the settings file; a newer app migrates an older file by it ([`FsSettingsStore::migrate`]).
/// 2 - the filter holds folders, files and masks; in 1 it was a list of folders.
const FORMAT_VERSION: u32 = 2;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ThemeMode {
    /// As the system's theme, following its changes.
    System,
    Light,
    #[default]
    Dark,
}

/// A missing field reads as its default, so a file of an older version still loads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub theme: ThemeMode,
    /// The code of the language of the UI (`en`, `ru`); `None` - the system's. The UI knows which exist.
    pub language: Option<String>,
    /// Where the deleted and the replaced files go - for the profiles that do not choose.
    pub deletion: DeletionMode,
    /// How the files in a versions folder are named.
    pub version_naming: VersionNaming,
    /// What is not synced in any profile - absolute paths and masks ([`crate::filter`]).
    pub filter: FilterRules,
    /// Whether a sync that deletes or replaces much of a side waits to be confirmed
    /// ([`crate::sync::mass_deletion`]).
    pub mass_deletion_warning: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: ThemeMode::default(),
            language: None,
            deletion: DeletionMode::default(),
            version_naming: VersionNaming::default(),
            filter: FilterRules::default(),
            mass_deletion_warning: true,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct SettingsFile {
    version: u32,
    #[serde(flatten)]
    settings: Settings,
}

pub struct FsSettingsStore {
    path: PathBuf,
}

impl FsSettingsStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Brings a file of an older version to the current one; run at the start, before anything reads it.
    /// A file that cannot be read or written is left as it is with a warning - `load` copes with it.
    pub fn migrate(&self) {
        if let Err(e) = migration::migrate(&self.path, FORMAT_VERSION) {
            log::warn!(
                "the settings are not migrated, {}: {e}",
                self.path.display()
            );
        }
    }

    /// Losing the settings is not worth failing the start of the app: a broken file is the defaults.
    pub fn load(&self) -> Settings {
        match json_file::read::<SettingsFile>(&self.path) {
            Ok(file) => file.map(|f| f.settings).unwrap_or_default(),
            Err(e) => {
                log::warn!(
                    "starting with the default settings, {}: {e}",
                    self.path.display()
                );
                Settings::default()
            }
        }
    }

    pub fn save(&self, settings: &Settings) -> io::Result<()> {
        let file = SettingsFile {
            version: FORMAT_VERSION,
            settings: settings.clone(),
        };
        json_file::write_atomic(&self.path, &file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store(dir: &tempfile::TempDir) -> FsSettingsStore {
        FsSettingsStore::new(dir.path().join("settings.json"))
    }

    #[test]
    fn no_file_is_the_defaults_dark_and_the_system_language() {
        let dir = tempfile::tempdir().unwrap();
        let settings = store(&dir).load();
        assert_eq!(settings.theme, ThemeMode::Dark);
        assert_eq!(settings.language, None);
        assert_eq!(settings.deletion, DeletionMode::Trash);
        assert_eq!(settings.version_naming, VersionNaming::TimestampFolder);
        assert!(settings.filter.is_empty());
        assert!(settings.mass_deletion_warning);
    }

    #[test]
    fn saves_and_loads() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings {
            theme: ThemeMode::System,
            language: Some("ru".into()),
            deletion: DeletionMode::Versioning,
            version_naming: VersionNaming::TimestampFile,
            filter: FilterRules {
                folders: vec![PathBuf::from("/data/cache")],
                files: vec![PathBuf::from("/data/notes.txt")],
                masks: vec!["*.tmp".into()],
            },
            mass_deletion_warning: false,
        };

        store(&dir).save(&settings).unwrap();
        assert_eq!(store(&dir).load(), settings);

        let text = std::fs::read_to_string(dir.path().join("settings.json")).unwrap();
        assert!(text.contains("\"version\": 2"));
    }

    #[test]
    fn a_broken_file_or_missing_fields_are_the_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");

        std::fs::write(&path, b"{").unwrap();
        assert_eq!(store(&dir).load(), Settings::default());

        std::fs::write(&path, br#"{ "version": 2, "theme": "light" }"#).unwrap();
        assert_eq!(
            store(&dir).load(),
            Settings {
                theme: ThemeMode::Light,
                ..Settings::default()
            }
        );
    }
}
