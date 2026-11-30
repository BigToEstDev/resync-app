//! The sync of a diff: what the user left in it is done on the side of each action - created, copied,
//! the deleted and the replaced taken away as the profile says (for good, the trash, the versions
//! folder) - with progress and cancel.

mod check;
mod copy;
mod deletion;
mod dispose;
mod error;
mod guard;
mod order;
mod run;
mod selection;
mod versions;

pub use copy::{CHUNK_SIZE, TEMP_PREFIX};
pub use deletion::{DeletionMode, VersionNaming};
pub use dispose::{Bin, Disposer, PermanentDisposer, SystemBin, TrashDisposer};
pub use error::SyncError;
pub use guard::{MASS_DELETION_MIN_FILES, MASS_DELETION_MIN_PERCENT, mass_deletion};
pub use order::{Totals, totals};
pub use run::{
    DoneNodes, FailureReason, ProgressSnapshot, SyncFailure, SyncProgress, SyncReport, Synced,
    sync, sync_with,
};
pub use selection::{CheckState, Selection};
pub use versions::{
    DESTINATION_SIDE, FsRename, Rename, SOURCE_SIDE, VersionsDisposer, local_now, version_stamp,
};

#[cfg(test)]
mod dispose_tests;
#[cfg(test)]
mod guard_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod two_way_tests;
