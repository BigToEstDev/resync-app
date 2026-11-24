use std::io;
use std::path::PathBuf;

use thiserror::Error;

use crate::profile::NotReady;

/// Why the diff of two folders could not be built. An entry inside the folders that cannot be read is not
/// an error - it is a skipped node of the tree.
#[derive(Debug, Error)]
pub enum DiffError {
    /// The profile may not be scanned now: a folder not chosen, gone, not a folder.
    #[error(transparent)]
    NotReady(#[from] NotReady),
    #[error("the folder {path} could not be read: {source}")]
    Unreadable {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("the diff was cancelled")]
    Cancelled,
}
