use std::io;
use std::path::PathBuf;

use thiserror::Error;

/// Why a rule is not added to a filter.
#[derive(Debug, Error)]
pub enum FilterError {
    #[error("it does not exist")]
    Missing,
    #[error("it is not a folder")]
    NotFolder,
    #[error("it is not a file")]
    NotFile,
    #[error("{path} could not be read: {source}")]
    Unreadable {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("the rule is already in the filter")]
    Duplicate,
    #[error("the folder is inside a folder of the filter")]
    InsideAdded,
    #[error("the source folder is not chosen")]
    SourceNotChosen,
    #[error("the folder is the source itself")]
    Root,
    #[error("it is not inside the source")]
    Outside,
    #[error("the mask is empty")]
    EmptyMask,
    #[error("a mask is matched with a name, it holds no `/` nor `\\`")]
    InvalidMask,
    #[error("a link or an entry that could not be read is not added from the diff")]
    NotAddable,
}
