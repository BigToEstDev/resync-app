use std::io;

use thiserror::Error;

/// Why an operation on profiles failed. The first ones are the user's to fix, `Io` is not.
#[derive(Debug, Error)]
pub enum ProfileError {
    #[error("the name of a profile is empty")]
    EmptyName,
    #[error("the name of a profile is longer than {max} characters")]
    NameTooLong { max: usize },
    #[error("a profile with this name already exists")]
    DuplicateName,
    #[error("there can be no more than {max} profiles")]
    LimitReached { max: usize },
    #[error("there is no such profile")]
    NotFound,
    #[error("the source and the destination are the same folder")]
    SamePath,
    #[error("one folder is inside the other")]
    NestedPath,
    #[error("the profiles could not be read or written: {0}")]
    Io(#[from] io::Error),
}
