use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::ProfileError;
use crate::fs_name::name_key;
use crate::sync::DeletionMode;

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
    /// Where the deleted and the replaced files go.
    pub deletion: DeletionMode,
    /// The versions folder - used with [`DeletionMode::Versioning`], kept while another mode is chosen.
    pub versions: Option<PathBuf>,
}

impl Default for SyncPair {
    fn default() -> Self {
        Self {
            source: None,
            destination: None,
            direction: SyncDirection::default(),
            show_diff: true,
            deletion: DeletionMode::default(),
            versions: None,
        }
    }
}

impl SyncPair {
    /// The versions folder when the deleted files go there; `None` with another mode.
    pub fn versions_in_use(&self) -> Option<&Path> {
        match self.deletion {
            DeletionMode::Versioning => self.versions.as_deref(),
            DeletionMode::Permanent | DeletionMode::Trash => None,
        }
    }

    /// The two folders may not be one folder, nor one inside the other: syncing them would copy a folder
    /// into itself or delete what it copies. The versions folder in use - the same with each of them: the
    /// versions would be synced, or the folders moved into the versions.
    pub fn validate(&self) -> Result<(), ProfileError> {
        let source = self.source.as_deref().map(normalized);
        let destination = self.destination.as_deref().map(normalized);

        if let (Some(source), Some(destination)) = (&source, &destination) {
            match relation(source, destination) {
                Relation::Same => return Err(ProfileError::SamePath),
                Relation::Nested => return Err(ProfileError::NestedPath),
                Relation::Apart => {}
            }
        }
        if let Some(versions) = self.versions_in_use().map(normalized) {
            for side in [&source, &destination].into_iter().flatten() {
                match relation(&versions, side) {
                    Relation::Same => return Err(ProfileError::VersionsSamePath),
                    Relation::Nested => return Err(ProfileError::VersionsNestedPath),
                    Relation::Apart => {}
                }
            }
        }
        Ok(())
    }
}

enum Relation {
    Same,
    /// One inside the other, either way.
    Nested,
    Apart,
}

fn relation(a: &[OsString], b: &[OsString]) -> Relation {
    if a == b {
        Relation::Same
    } else if a.starts_with(b) || b.starts_with(a) {
        Relation::Nested
    } else {
        Relation::Apart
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

    fn with_versions(versions: &str) -> SyncPair {
        SyncPair {
            deletion: DeletionMode::Versioning,
            versions: Some(versions.into()),
            ..pair("/data/docs", "/backup/docs")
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
    fn a_versions_folder_apart_is_valid() {
        assert!(with_versions("/versions/docs").validate().is_ok());
        assert!(with_versions("/backup/docs-versions").validate().is_ok());
    }

    #[test]
    fn the_versions_folder_may_not_be_the_source_or_the_destination() {
        for folder in ["/data/docs", "/backup/./docs/"] {
            assert!(matches!(
                with_versions(folder).validate(),
                Err(ProfileError::VersionsSamePath)
            ));
        }
    }

    #[test]
    fn the_versions_folder_may_not_be_inside_a_side_nor_hold_one() {
        for folder in [
            "/data/docs/versions",
            "/backup/docs/old",
            "/data",
            "/backup",
        ] {
            assert!(
                matches!(
                    with_versions(folder).validate(),
                    Err(ProfileError::VersionsNestedPath)
                ),
                "{folder}"
            );
        }
    }

    #[test]
    fn a_versions_folder_kept_for_another_mode_is_not_checked() {
        for deletion in [DeletionMode::Trash, DeletionMode::Permanent] {
            let pair = SyncPair {
                deletion,
                ..with_versions("/data/docs")
            };
            assert!(pair.validate().is_ok());
            assert_eq!(pair.versions_in_use(), None);
        }
    }

    #[test]
    fn missing_fields_read_as_empty_one_way_with_the_differences_shown_to_the_trash() {
        let pair: SyncPair = serde_json::from_str("{}").unwrap();
        assert_eq!(pair, SyncPair::default());
        assert_eq!(pair.direction, SyncDirection::OneWay);
        assert!(pair.show_diff);
        assert_eq!(pair.deletion, DeletionMode::Trash);
        assert_eq!(pair.versions, None);
    }

    #[test]
    fn a_pair_of_an_older_version_shows_the_differences_and_goes_to_the_trash() {
        let pair: SyncPair =
            serde_json::from_str(r#"{"source":"/docs","direction":"twoWay"}"#).unwrap();
        assert!(pair.show_diff);
        assert_eq!(pair.direction, SyncDirection::TwoWay);
        assert_eq!(pair.deletion, DeletionMode::Trash);
    }
}
