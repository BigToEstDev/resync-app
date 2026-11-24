//! The sync of a diff: what the user left in it is done to the destination - created, copied, the deleted
//! and the replaced taken away as the profile says (for good, the trash, the versions folder) - with
//! progress and cancel.

mod check;
mod copy;
mod deletion;
mod dispose;
mod error;
mod order;
mod run;
mod selection;
mod versions;

pub use copy::{CHUNK_SIZE, TEMP_PREFIX};
pub use deletion::{DeletionMode, VersionNaming};
pub use dispose::{Bin, Disposer, PermanentDisposer, SystemBin, TrashDisposer};
pub use error::SyncError;
pub use order::{Totals, totals};
pub use run::{FailureReason, ProgressSnapshot, SyncFailure, SyncProgress, SyncReport, sync};
pub use selection::{CheckState, Selection};
pub use versions::{
    DESTINATION_SIDE, FsRename, Rename, VersionsDisposer, local_now, version_stamp,
};

#[cfg(test)]
mod dispose_tests;
#[cfg(test)]
mod tests;
