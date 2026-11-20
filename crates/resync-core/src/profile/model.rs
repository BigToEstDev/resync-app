use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use super::{ProfileName, SyncPair};

/// The id of a profile; also the name of its file, so renaming a profile never moves the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ProfileId(Uuid);

impl ProfileId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// `None` for anything but a UUID - which also keeps a path out of a file name.
    pub fn parse(raw: &str) -> Option<Self> {
        Uuid::parse_str(raw).ok().map(Self)
    }
}

impl Default for ProfileId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for ProfileId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

/// A sync profile: one tab of the app - its name and what it syncs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: ProfileId,
    pub name: ProfileName,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    /// Absent in a file written before the card - then empty, one way.
    #[serde(default)]
    pub sync: SyncPair,
}

impl Profile {
    pub fn new(name: ProfileName) -> Self {
        Self {
            id: ProfileId::new(),
            name,
            created_at: OffsetDateTime::now_utc(),
            sync: SyncPair::default(),
        }
    }
}
