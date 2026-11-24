//! The sync of a diff: what the user left in it is done to the destination - removed to the trash,
//! created, copied - with progress and cancel.

mod check;
mod copy;
mod deletion;
mod error;
mod order;
mod remove;
mod run;
mod selection;

pub use copy::{CHUNK_SIZE, TEMP_PREFIX};
pub use deletion::{DeletionMode, VersionNaming};
pub use error::SyncError;
pub use order::{Totals, totals};
pub use remove::{Remover, TrashRemover};
pub use run::{FailureReason, ProgressSnapshot, SyncFailure, SyncProgress, SyncReport, sync};
pub use selection::{CheckState, Selection};

#[cfg(test)]
mod tests;
