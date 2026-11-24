use thiserror::Error;

use crate::profile::NotReady;

/// Why a sync did not start. A file that fails during the sync is not an error - it is a failure in the
/// report, the sync goes on.
#[derive(Debug, Error)]
pub enum SyncError {
    /// The folders changed since the diff was built: nothing is done, the diff is to be built again.
    #[error("{changed} entries changed since the diff was built")]
    Outdated { changed: u64 },
    /// The profile may not be synced now: a folder gone since the diff, not a folder.
    #[error(transparent)]
    NotReady(#[from] NotReady),
}
