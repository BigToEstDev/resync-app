use std::io;
use std::path::PathBuf;

use thiserror::Error;

/// Why a folder is not added to a filter.
#[derive(Debug, Error)]
pub enum FilterError {
    #[error("the folder does not exist")]
    Missing,
    #[error("it is not a folder")]
    NotFolder,
    #[error("the folder {path} could not be read: {source}")]
    Unreadable {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("the folder is already in the filter")]
    Duplicate,
    #[error("the folder is inside a folder of the filter")]
    InsideAdded,
    #[error("the source folder is not chosen")]
    SourceNotChosen,
    #[error("the folder is the source itself")]
    Root,
    #[error("the folder is not inside the source")]
    Outside,
}
