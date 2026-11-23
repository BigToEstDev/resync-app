use resync_core::diff::DiffError;
use resync_core::profile::ProfileError;
use resync_core::sync::SyncError;
use serde::Serialize;

use crate::diffs::DiffsError;

/// What a command returns to the UI on failure: `{ kind: "duplicateName" }`, `{ kind: "nameTooLong", max }`.
/// The UI shows its own text by `kind`; `unexpected` is the "something went wrong" case.
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum CommandError {
    EmptyName,
    NameTooLong {
        max: usize,
    },
    DuplicateName,
    LimitReached {
        max: usize,
    },
    NotFound,
    /// The only preset may not be deleted.
    LastPreset,
    SamePath,
    NestedPath,
    /// The diff: a folder of the pair is not chosen, missing, not a folder or unreadable; the build was
    /// cancelled; there is no ready diff to read.
    FoldersNotChosen,
    SourceMissing,
    SourceNotFolder,
    DestinationNotFolder,
    FolderUnreadable {
        path: String,
    },
    Cancelled,
    DiffNotReady,
    /// The sync: the diff named is not the profile's current one, or its folders are not the profile's
    /// any more; the profile is being synced; the folders changed since the diff - nothing is done;
    /// the destination folder could not be created.
    DiffStale,
    SyncBusy,
    DiffOutdated {
        changed: u64,
    },
    DestinationUnavailable {
        path: String,
    },
    Unexpected,
}

impl CommandError {
    /// Logs the cause - the UI gets only the kind.
    pub fn unexpected(where_: &str, cause: impl std::fmt::Display) -> Self {
        log::error!("{where_}: {cause}");
        Self::Unexpected
    }
}

impl From<ProfileError> for CommandError {
    fn from(error: ProfileError) -> Self {
        match error {
            ProfileError::EmptyName => Self::EmptyName,
            ProfileError::NameTooLong { max } => Self::NameTooLong { max },
            ProfileError::DuplicateName => Self::DuplicateName,
            ProfileError::LimitReached { max } => Self::LimitReached { max },
            ProfileError::NotFound => Self::NotFound,
            ProfileError::LastPreset => Self::LastPreset,
            ProfileError::SamePath => Self::SamePath,
            ProfileError::NestedPath => Self::NestedPath,
            ProfileError::Io(e) => Self::unexpected("profiles", e),
        }
    }
}

impl From<DiffError> for CommandError {
    fn from(error: DiffError) -> Self {
        match error {
            DiffError::NotChosen => Self::FoldersNotChosen,
            DiffError::InvalidPair(e) => e.into(),
            DiffError::SourceMissing => Self::SourceMissing,
            DiffError::SourceNotFolder => Self::SourceNotFolder,
            DiffError::DestinationNotFolder => Self::DestinationNotFolder,
            DiffError::Unreadable { path, source } => {
                log::warn!("diff: {} could not be read: {source}", path.display());
                Self::FolderUnreadable {
                    path: path.display().to_string(),
                }
            }
            DiffError::Cancelled => Self::Cancelled,
        }
    }
}

impl From<DiffsError> for CommandError {
    fn from(error: DiffsError) -> Self {
        match error {
            DiffsError::NotReady => Self::DiffNotReady,
            DiffsError::Stale => Self::DiffStale,
            DiffsError::Busy => Self::SyncBusy,
            DiffsError::NoSuchNode => Self::NotFound,
        }
    }
}

impl From<SyncError> for CommandError {
    fn from(error: SyncError) -> Self {
        match error {
            SyncError::Outdated { changed } => Self::DiffOutdated { changed },
            SyncError::DestinationUnavailable { path, source } => {
                log::warn!("sync: the destination could not be created: {source}");
                Self::DestinationUnavailable {
                    path: path.display().to_string(),
                }
            }
        }
    }
}
