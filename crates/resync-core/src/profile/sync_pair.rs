use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::ProfileError;
use crate::diff::Roots;
use crate::filter::{FilterRules, check_mask};
use crate::fs_name::{Relation, path_key, relation};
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
    /// What is not synced, from the root of the pair - on both sides ([`crate::filter`]).
    pub filter: FilterRules,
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
            filter: FilterRules::default(),
        }
    }
}

impl SyncPair {
    /// The two folders; `None` - one is not chosen.
    pub fn roots(&self) -> Option<Roots> {
        Some(Roots {
            source: self.source.clone()?,
            destination: self.destination.clone()?,
        })
    }

    /// Whether the baseline of the last two-way sync still tells what changed after the pair becomes
    /// `next`: the same direction, the same folders. One way the destination changes without it, other
    /// folders are other files - it would delete what was never synced.
    pub fn keeps_baseline(&self, next: &SyncPair) -> bool {
        let same = |a: &Option<PathBuf>, b: &Option<PathBuf>| {
            a.as_deref().map(path_key) == b.as_deref().map(path_key)
        };
        self.direction == next.direction
            && same(&self.source, &next.source)
            && same(&self.destination, &next.destination)
    }

    /// The versions folder when the deleted files go there; `None` with another mode.
    pub fn versions_in_use(&self) -> Option<&Path> {
        match self.deletion {
            DeletionMode::Versioning => self.versions.as_deref(),
            DeletionMode::Permanent | DeletionMode::Trash => None,
        }
    }

    /// The folders and the files of the filter are relative to the root, under it; its masks are names,
    /// trimmed ([`ProfileError::InvalidFilter`]).
    /// The two folders may not be one folder, nor one inside the other: syncing them would copy a folder
    /// into itself or delete what it copies. The versions folder in use - the same with each of them: the
    /// versions would be synced, or the folders moved into the versions.
    pub fn validate(&self) -> Result<(), ProfileError> {
        let source = self.source.as_deref().map(path_key);
        let destination = self.destination.as_deref().map(path_key);

        if let (Some(source), Some(destination)) = (&source, &destination) {
            match relation(source, destination) {
                Relation::Same => return Err(ProfileError::SamePath),
                Relation::Inside | Relation::Holds => return Err(ProfileError::NestedPath),
                Relation::Apart => {}
            }
        }
        if let Some(versions) = self.versions_in_use().map(path_key) {
            for side in [&source, &destination].into_iter().flatten() {
                match relation(&versions, side) {
                    Relation::Same => return Err(ProfileError::VersionsSamePath),
                    Relation::Inside | Relation::Holds => {
                        return Err(ProfileError::VersionsNestedPath);
                    }
                    Relation::Apart => {}
                }
            }
        }
        let filter = &self.filter;
        let paths_inside = filter
            .folders
            .iter()
            .chain(&filter.files)
            .all(|path| is_inside_root(path));
        let masks_valid = filter
            .masks
            .iter()
            .all(|mask| check_mask(mask).is_ok_and(|checked| checked == mask));
        if !paths_inside || !masks_valid {
            return Err(ProfileError::InvalidFilter);
        }
        Ok(())
    }
}

/// A folder or a file of the filter of a pair: under its root, never the root itself nor out of it.
fn is_inside_root(path: &Path) -> bool {
    let mut parts = path
        .components()
        .filter(|c| !matches!(c, Component::CurDir))
        .peekable();
    parts.peek().is_some() && parts.all(|c| matches!(c, Component::Normal(_)))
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
    fn the_filter_holds_only_folders_and_files_under_the_root() {
        let kinds: [fn(&str) -> FilterRules; 2] = [
            |path| FilterRules {
                folders: vec![path.into()],
                ..FilterRules::default()
            },
            |path| FilterRules {
                files: vec![path.into()],
                ..FilterRules::default()
            },
        ];
        for rules in kinds {
            let with = |path: &str| SyncPair {
                filter: rules(path),
                ..pair("/data/docs", "/backup/docs")
            };
            assert!(with("cache").validate().is_ok());
            assert!(with("./a/b").validate().is_ok());
            for path in ["", ".", "..", "a/../b", "/data/docs/cache"] {
                assert!(
                    matches!(with(path).validate(), Err(ProfileError::InvalidFilter)),
                    "{path}"
                );
            }
        }
    }

    #[test]
    fn the_masks_of_the_filter_are_names_trimmed() {
        let with_mask = |mask: &str| SyncPair {
            filter: FilterRules {
                masks: vec![mask.into()],
                ..FilterRules::default()
            },
            ..pair("/data/docs", "/backup/docs")
        };
        assert!(with_mask("*.tmp").validate().is_ok());
        for mask in ["", " *.tmp", "cache/*.tmp", r"cache\*.tmp"] {
            assert!(
                matches!(with_mask(mask).validate(), Err(ProfileError::InvalidFilter)),
                "{mask}"
            );
        }
    }

    #[test]
    fn the_baseline_is_kept_only_with_the_same_direction_and_folders() {
        let two_way = SyncPair {
            direction: SyncDirection::TwoWay,
            ..pair("/data/docs", "/backup/docs")
        };
        let kept = SyncPair {
            show_diff: false,
            deletion: DeletionMode::Permanent,
            filter: FilterRules {
                masks: vec!["*.tmp".into()],
                ..FilterRules::default()
            },
            ..pair("/data/./docs/", "/backup/docs")
        };
        let kept = SyncPair {
            direction: SyncDirection::TwoWay,
            ..kept
        };
        assert!(two_way.keeps_baseline(&kept));

        let one_way = SyncPair {
            direction: SyncDirection::OneWay,
            ..two_way.clone()
        };
        let moved = SyncPair {
            destination: Some("/backup/other".into()),
            ..two_way.clone()
        };
        let unchosen = SyncPair {
            source: None,
            ..two_way.clone()
        };
        for next in [one_way, moved, unchosen] {
            assert!(!two_way.keeps_baseline(&next), "{next:?}");
        }
    }

    #[test]
    fn the_roots_are_both_folders_chosen() {
        let roots = pair("/data/docs", "/backup/docs").roots().unwrap();
        assert_eq!(roots.source, PathBuf::from("/data/docs"));
        assert_eq!(roots.destination, PathBuf::from("/backup/docs"));
        let half = SyncPair {
            destination: None,
            ..pair("/data/docs", "/backup/docs")
        };
        assert_eq!(half.roots(), None);
    }

    #[test]
    fn missing_fields_read_as_empty_one_way_with_the_differences_shown_to_the_trash() {
        let pair: SyncPair = serde_json::from_str("{}").unwrap();
        assert_eq!(pair, SyncPair::default());
        assert_eq!(pair.direction, SyncDirection::OneWay);
        assert!(pair.show_diff);
        assert_eq!(pair.deletion, DeletionMode::Trash);
        assert_eq!(pair.versions, None);
        assert!(pair.filter.is_empty());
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
