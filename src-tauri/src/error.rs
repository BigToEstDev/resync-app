use resync_core::diff::{DiffError, ResolveError};
use resync_core::filter::{FilterError, PairFiltered};
use resync_core::profile::{NotReady, ProfileError};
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
    /// The versions folder is the source or the destination, or one is inside the other.
    VersionsSamePath,
    VersionsNestedPath,
    /// A folder of the profile's filter is not under the root of the pair.
    InvalidFilter,
    /// The source or the destination is in the global filter, or inside a folder of it.
    SourceFiltered,
    DestinationFiltered,
    /// A folder is not added to a filter: gone, not a folder, already there or inside one that is; for
    /// a profile - no source chosen, the source itself, not inside the source.
    FilterMissing,
    FilterNotFolder,
    FilterDuplicate,
    FilterInsideAdded,
    FilterSourceNotChosen,
    FilterRoot,
    FilterOutside,
    FilterNotFile,
    FilterEmptyMask,
    FilterInvalidMask,
    /// A node of the diff that is not added to the filter: a link, an entry that could not be read.
    FilterNotAddable,
    /// The profile may not be scanned or synced: a folder of it is not chosen, missing, not a folder or
    /// unreadable; then the diff: the build was cancelled; there is no ready diff to read.
    FoldersNotChosen,
    SourceMissing,
    SourceNotFolder,
    DestinationMissing,
    DestinationNotFolder,
    VersionsNotChosen,
    VersionsMissing,
    VersionsNotFolder,
    FolderUnreadable {
        path: String,
    },
    Cancelled,
    DiffNotReady,
    /// The sync: the diff named is not the profile's current one, or its folders are not the profile's
    /// any more; the profile is being synced; the folders changed since the diff - nothing is done.
    DiffStale,
    SyncBusy,
    DiffOutdated {
        changed: u64,
    },
    /// The sync deletes or replaces `count` files - much of a side: it waits to be confirmed.
    MassDeletion {
        count: u64,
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
            ProfileError::VersionsSamePath => Self::VersionsSamePath,
            ProfileError::VersionsNestedPath => Self::VersionsNestedPath,
            ProfileError::InvalidFilter => Self::InvalidFilter,
            ProfileError::Io(e) => Self::unexpected("profiles", e),
        }
    }
}

impl From<NotReady> for CommandError {
    fn from(error: NotReady) -> Self {
        match error {
            NotReady::NotChosen => Self::FoldersNotChosen,
            NotReady::VersionsNotChosen => Self::VersionsNotChosen,
            NotReady::Invalid(e) => e.into(),
            NotReady::SourceMissing => Self::SourceMissing,
            NotReady::SourceNotFolder => Self::SourceNotFolder,
            NotReady::DestinationMissing => Self::DestinationMissing,
            NotReady::DestinationNotFolder => Self::DestinationNotFolder,
            NotReady::VersionsMissing => Self::VersionsMissing,
            NotReady::VersionsNotFolder => Self::VersionsNotFolder,
            NotReady::SourceFiltered => Self::SourceFiltered,
            NotReady::DestinationFiltered => Self::DestinationFiltered,
            NotReady::Unreadable { path, source } => unreadable(&path, &source),
        }
    }
}

impl From<PairFiltered> for CommandError {
    fn from(side: PairFiltered) -> Self {
        match side {
            PairFiltered::Source => Self::SourceFiltered,
            PairFiltered::Destination => Self::DestinationFiltered,
        }
    }
}

impl From<FilterError> for CommandError {
    fn from(error: FilterError) -> Self {
        match error {
            FilterError::Missing => Self::FilterMissing,
            FilterError::NotFolder => Self::FilterNotFolder,
            FilterError::NotFile => Self::FilterNotFile,
            FilterError::Unreadable { path, source } => unreadable(&path, &source),
            FilterError::Duplicate => Self::FilterDuplicate,
            FilterError::InsideAdded => Self::FilterInsideAdded,
            FilterError::SourceNotChosen => Self::FilterSourceNotChosen,
            FilterError::Root => Self::FilterRoot,
            FilterError::Outside => Self::FilterOutside,
            FilterError::EmptyMask => Self::FilterEmptyMask,
            FilterError::InvalidMask => Self::FilterInvalidMask,
            FilterError::NotAddable => Self::FilterNotAddable,
        }
    }
}

impl From<DiffError> for CommandError {
    fn from(error: DiffError) -> Self {
        match error {
            DiffError::NotReady(e) => e.into(),
            DiffError::Unreadable { path, source } => unreadable(&path, &source),
            DiffError::Cancelled => Self::Cancelled,
        }
    }
}

fn unreadable(path: &std::path::Path, source: &std::io::Error) -> CommandError {
    log::warn!("{} could not be read: {source}", path.display());
    CommandError::FolderUnreadable {
        path: path.display().to_string(),
    }
}

impl From<DiffsError> for CommandError {
    fn from(error: DiffsError) -> Self {
        match error {
            DiffsError::NotReady => Self::DiffNotReady,
            DiffsError::Stale => Self::DiffStale,
            DiffsError::Busy => Self::SyncBusy,
            DiffsError::NoSuchNode | DiffsError::Resolve(ResolveError::NoSuchNode) => {
                Self::NotFound
            }
            // The UI offers the choice only for a conflict, and the folder is read before
            DiffsError::Resolve(error) => Self::unexpected("diff resolve", error),
        }
    }
}

impl From<SyncError> for CommandError {
    fn from(error: SyncError) -> Self {
        match error {
            SyncError::Outdated { changed } => Self::DiffOutdated { changed },
            SyncError::NotReady(e) => e.into(),
        }
    }
}
