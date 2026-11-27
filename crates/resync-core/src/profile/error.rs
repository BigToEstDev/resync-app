use std::io;

use thiserror::Error;

/// Why an operation on profiles or presets failed. The first ones are the user's to fix, `Io` is not.
#[derive(Debug, Error)]
pub enum ProfileError {
    #[error("the name is empty")]
    EmptyName,
    #[error("the name is longer than {max} characters")]
    NameTooLong { max: usize },
    #[error("this name is already taken")]
    DuplicateName,
    #[error("there can be no more than {max}")]
    LimitReached { max: usize },
    #[error("there is no such profile or preset")]
    NotFound,
    #[error("the last preset may not be deleted")]
    LastPreset,
    #[error("the source and the destination are the same folder")]
    SamePath,
    #[error("one folder is inside the other")]
    NestedPath,
    #[error("the versions folder is the source or the destination")]
    VersionsSamePath,
    #[error("the versions folder is inside the source or the destination, or holds one of them")]
    VersionsNestedPath,
    #[error(
        "a folder or a file of the filter is not under the root of the pair, or a mask is not a name"
    )]
    InvalidFilter,
    #[error("the profiles could not be read or written: {0}")]
    Io(#[from] io::Error),
}
