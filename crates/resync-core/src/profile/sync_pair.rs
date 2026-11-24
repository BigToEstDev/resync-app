use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::ProfileError;
use crate::fs_name::name_key;

/// Which way the files go.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SyncDirection {
    /// From the source to the destination.
    #[default]
    OneWay,
    /// Both ways.
    TwoWay,
}

/// The two folders of a profile, the way between them and how the sync goes. A folder not chosen yet is
/// `None`; a missing field reads as its default, so a file of an older version still loads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SyncPair {
    pub source: Option<PathBuf>,
    pub destination: Option<PathBuf>,
    pub direction: SyncDirection,
    /// The differences are shown before the sync; off - the sync goes right after the scan.
    pub show_diff: bool,
}

impl Default for SyncPair {
    fn default() -> Self {
        Self {
            source: None,
            destination: None,
            direction: SyncDirection::default(),
            show_diff: true,
        }
    }
}

impl SyncPair {
    /// The two folders may not be one folder, nor one inside the other: syncing them would copy a folder
    /// into itself or delete what it copies.
    pub fn validate(&self) -> Result<(), ProfileError> {
        let (Some(source), Some(destination)) = (&self.source, &self.destination) else {
            return Ok(());
        };
        let source = normalized(source);
        let destination = normalized(destination);

        if source == destination {
            return Err(ProfileError::SamePath);
        }
        if source.starts_with(&destination) || destination.starts_with(&source) {
            return Err(ProfileError::NestedPath);
        }
        Ok(())
    }
}

/// The parts of a path for comparing it: without `.` and trailing separators, and without the case where
/// the file system ignores it (Windows, macOS). Lexical only - the folders may be on a drive that is not
/// connected now.
fn normalized(path: &Path) -> Vec<OsString> {
    path.components()
        .filter(|c| !matches!(c, Component::CurDir))
        .map(|c| name_key(c.as_os_str()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(source: &str, destination: &str) -> SyncPair {
        SyncPair {
            source: Some(source.into()),
            destination: Some(destination.into()),
            ..SyncPair::default()
        }
    }

    #[test]
    fn a_pair_not_chosen_yet_is_valid() {
        assert!(SyncPair::default().validate().is_ok());
        let half = SyncPair {
            source: Some("/docs".into()),
            ..SyncPair::default()
        };
        assert!(half.validate().is_ok());
    }

    #[test]
    fn different_folders_are_valid() {
        assert!(pair("/data/docs", "/backup/docs").validate().is_ok());
        // A common prefix of the name is not nesting
        assert!(pair("/data/docs", "/data/docs-old").validate().is_ok());
    }

    #[test]
    fn the_same_folder_is_refused() {
        assert!(matches!(
            pair("/data/docs", "/data/./docs/").validate(),
            Err(ProfileError::SamePath)
        ));
    }

    #[test]
    fn a_folder_inside_the_other_is_refused_either_way() {
        assert!(matches!(
            pair("/data", "/data/docs").validate(),
            Err(ProfileError::NestedPath)
        ));
        assert!(matches!(
            pair("/data/docs", "/data").validate(),
            Err(ProfileError::NestedPath)
        ));
    }

    #[cfg(windows)]
    #[test]
    fn the_case_is_ignored_on_windows() {
        assert!(matches!(
            pair(r"D:\Docs", r"d:\docs").validate(),
            Err(ProfileError::SamePath)
        ));
    }

    #[test]
    fn missing_fields_read_as_empty_one_way_with_the_differences_shown() {
        let pair: SyncPair = serde_json::from_str("{}").unwrap();
        assert_eq!(pair, SyncPair::default());
        assert_eq!(pair.direction, SyncDirection::OneWay);
        assert!(pair.show_diff);
    }

    #[test]
    fn a_pair_of_an_older_version_shows_the_differences() {
        let pair: SyncPair =
            serde_json::from_str(r#"{"source":"/docs","direction":"twoWay"}"#).unwrap();
        assert!(pair.show_diff);
        assert_eq!(pair.direction, SyncDirection::TwoWay);
    }
}
