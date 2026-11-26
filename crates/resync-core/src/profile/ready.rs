//! Whether a profile may be scanned or synced now: every folder it names is chosen, is there and is a
//! folder, the source and the destination are not in the global filter. Nothing is created - every folder is the user's choice; a folder gone since (a drive taken
//! out) stops the scan and the sync before they start.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use thiserror::Error;

use super::{ProfileError, SyncPair};
use crate::filter::{PairFiltered, check_pair};
use crate::sync::DeletionMode;

/// Why the profile may not be scanned or synced now.
#[derive(Debug, Error)]
pub enum NotReady {
    #[error("the source or the destination folder is not chosen")]
    NotChosen,
    #[error("the versions folder is not chosen")]
    VersionsNotChosen,
    #[error(transparent)]
    Invalid(#[from] ProfileError),
    #[error("the source folder does not exist")]
    SourceMissing,
    #[error("the source is not a folder")]
    SourceNotFolder,
    #[error("the destination folder does not exist")]
    DestinationMissing,
    #[error("the destination is not a folder")]
    DestinationNotFolder,
    #[error("the versions folder does not exist")]
    VersionsMissing,
    #[error("the versions folder is not a folder")]
    VersionsNotFolder,
    #[error("the source folder is in the global filter")]
    SourceFiltered,
    #[error("the destination folder is in the global filter")]
    DestinationFiltered,
    #[error("the folder {path} could not be read: {source}")]
    Unreadable {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

/// Checks the pair before a scan or a sync: chosen, valid ([`SyncPair::validate`]), not in the global
/// filter `global` ([`check_pair`]), every folder there.
pub fn check_ready(pair: &SyncPair, global: &[PathBuf]) -> Result<(), NotReady> {
    let (Some(source), Some(destination)) = (&pair.source, &pair.destination) else {
        return Err(NotReady::NotChosen);
    };
    let versions = match pair.deletion {
        DeletionMode::Versioning => Some(
            pair.versions
                .as_deref()
                .ok_or(NotReady::VersionsNotChosen)?,
        ),
        DeletionMode::Permanent | DeletionMode::Trash => None,
    };
    pair.validate()?;
    check_pair(pair, global).map_err(|side| match side {
        PairFiltered::Source => NotReady::SourceFiltered,
        PairFiltered::Destination => NotReady::DestinationFiltered,
    })?;

    folder(source, NotReady::SourceMissing, NotReady::SourceNotFolder)?;
    folder(
        destination,
        NotReady::DestinationMissing,
        NotReady::DestinationNotFolder,
    )?;
    if let Some(versions) = versions {
        folder(
            versions,
            NotReady::VersionsMissing,
            NotReady::VersionsNotFolder,
        )?;
    }
    Ok(())
}

/// `path` is there and is a folder; else `missing` / `not_folder`.
pub(crate) fn folder(path: &Path, missing: NotReady, not_folder: NotReady) -> Result<(), NotReady> {
    match fs::metadata(path) {
        Ok(metadata) if metadata.is_dir() => Ok(()),
        Ok(_) => Err(not_folder),
        Err(e) if e.kind() == ErrorKind::NotFound => Err(missing),
        Err(source) => Err(NotReady::Unreadable {
            path: path.to_path_buf(),
            source,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Folders {
        _dir: tempfile::TempDir,
        root: PathBuf,
    }

    impl Folders {
        /// `source`, `destination` and `versions`, all there.
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path().to_path_buf();
            for name in ["source", "destination", "versions"] {
                fs::create_dir(root.join(name)).unwrap();
            }
            Self { _dir: dir, root }
        }

        fn pair(&self, deletion: DeletionMode) -> SyncPair {
            SyncPair {
                source: Some(self.root.join("source")),
                destination: Some(self.root.join("destination")),
                deletion,
                versions: Some(self.root.join("versions")),
                ..SyncPair::default()
            }
        }
    }

    #[test]
    fn a_pair_with_every_folder_there_is_ready() {
        let f = Folders::new();
        for deletion in [
            DeletionMode::Permanent,
            DeletionMode::Trash,
            DeletionMode::Versioning,
        ] {
            assert!(check_ready(&f.pair(deletion), &[]).is_ok());
        }
    }

    #[test]
    fn a_folder_not_chosen_is_not_ready() {
        let f = Folders::new();
        let mut pair = f.pair(DeletionMode::Versioning);
        pair.versions = None;
        assert!(matches!(
            check_ready(&pair, &[]),
            Err(NotReady::VersionsNotChosen)
        ));

        pair.destination = None;
        assert!(matches!(check_ready(&pair, &[]), Err(NotReady::NotChosen)));
    }

    #[test]
    fn an_invalid_pair_is_not_ready() {
        let f = Folders::new();
        let mut pair = f.pair(DeletionMode::Versioning);
        pair.versions = pair.destination.clone();
        assert!(matches!(
            check_ready(&pair, &[]),
            Err(NotReady::Invalid(ProfileError::VersionsSamePath))
        ));
    }

    #[test]
    fn a_missing_folder_is_not_ready_and_is_not_created() {
        for (name, expected) in [
            ("source", "SourceMissing"),
            ("destination", "DestinationMissing"),
            ("versions", "VersionsMissing"),
        ] {
            let f = Folders::new();
            fs::remove_dir(f.root.join(name)).unwrap();

            let error = check_ready(&f.pair(DeletionMode::Versioning), &[]).unwrap_err();

            assert_eq!(format!("{error:?}"), expected);
            assert!(!f.root.join(name).exists());
        }
    }

    #[test]
    fn a_file_in_place_of_a_folder_is_not_ready() {
        for (name, expected) in [
            ("source", "SourceNotFolder"),
            ("destination", "DestinationNotFolder"),
            ("versions", "VersionsNotFolder"),
        ] {
            let f = Folders::new();
            fs::remove_dir(f.root.join(name)).unwrap();
            fs::write(f.root.join(name), "a file").unwrap();

            let error = check_ready(&f.pair(DeletionMode::Versioning), &[]).unwrap_err();

            assert_eq!(format!("{error:?}"), expected);
        }
    }

    #[test]
    fn the_versions_folder_of_another_mode_is_not_looked_at() {
        let f = Folders::new();
        fs::remove_dir(f.root.join("versions")).unwrap();
        assert!(check_ready(&f.pair(DeletionMode::Trash), &[]).is_ok());
        assert!(check_ready(&f.pair(DeletionMode::Permanent), &[]).is_ok());
    }

    #[test]
    fn a_side_in_the_global_filter_is_not_ready() {
        let f = Folders::new();
        let pair = f.pair(DeletionMode::Trash);
        let error = check_ready(&pair, &[f.root.join("destination")]).unwrap_err();
        assert_eq!(format!("{error:?}"), "DestinationFiltered");
        let error = check_ready(&pair, std::slice::from_ref(&f.root)).unwrap_err();
        assert_eq!(format!("{error:?}"), "SourceFiltered");
    }
}
