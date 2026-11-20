use resync_core::profile::ProfileError;
use serde::Serialize;

/// What a command returns to the UI on failure: `{ kind: "duplicateName" }`, `{ kind: "nameTooLong", max }`.
/// The UI shows its own text by `kind`; `unexpected` is the "something went wrong" case.
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum CommandError {
    EmptyName,
    NameTooLong { max: usize },
    DuplicateName,
    LimitReached { max: usize },
    NotFound,
    SamePath,
    NestedPath,
    Unexpected,
}

impl CommandError {
    /// Logs the cause - the UI gets only the kind.
    pub fn unexpected(where_: &str, cause: impl std::fmt::Display) -> Self {
        log::error!("{where_}: {cause}");
        Self::Unexpected
    }
}

impl From<ProfileError> for CommandError {
    fn from(error: ProfileError) -> Self {
        match error {
            ProfileError::EmptyName => Self::EmptyName,
            ProfileError::NameTooLong { max } => Self::NameTooLong { max },
            ProfileError::DuplicateName => Self::DuplicateName,
            ProfileError::LimitReached { max } => Self::LimitReached { max },
            ProfileError::NotFound => Self::NotFound,
            ProfileError::SamePath => Self::SamePath,
            ProfileError::NestedPath => Self::NestedPath,
            ProfileError::Io(e) => Self::unexpected("profiles", e),
        }
    }
}
