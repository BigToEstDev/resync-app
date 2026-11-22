use std::io;
use std::path::PathBuf;

use thiserror::Error;

use crate::profile::ProfileError;

/// Why the diff of two folders could not be built. An entry inside the folders that cannot be read is not
/// an error - it is a skipped node of the tree.
#[derive(Debug, Error)]
pub enum DiffError {
    #[error("the source or the destination folder is not chosen")]
    NotChosen,
    #[error(transparent)]
    InvalidPair(#[from] ProfileError),
    #[error("the source folder does not exist")]
    SourceMissing,
    #[error("the source is not a folder")]
    SourceNotFolder,
    #[error("the destination is not a folder")]
    DestinationNotFolder,
    #[error("the folder {path} could not be read: {source}")]
    Unreadable {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("the diff was cancelled")]
    Cancelled,
}
