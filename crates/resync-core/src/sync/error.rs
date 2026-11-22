use std::io;
use std::path::PathBuf;

use thiserror::Error;

/// Why a sync did not start. A file that fails during the sync is not an error - it is a failure in the
/// report, the sync goes on.
#[derive(Debug, Error)]
pub enum SyncError {
    /// The folders changed since the diff was built: nothing is done, the diff is to be built again.
    #[error("{changed} entries changed since the diff was built")]
    Outdated { changed: u64 },
    #[error("the destination folder {path} could not be created: {source}")]
    DestinationUnavailable {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}
