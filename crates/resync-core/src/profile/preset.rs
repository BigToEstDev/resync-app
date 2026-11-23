use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use super::id::uuid_id;
use super::store::Record;
use super::{ProfileId, ProfileName};

/// The name of the preset made for the profiles of an older version; the user may rename it.
pub const DEFAULT_PRESET_NAME: &str = "Default";

uuid_id!(
    /// The id of a preset; also the name of its file.
    PresetId
);

/// A preset: a set of profiles - tabs - the app switches between. Remembers its own tabs: their order
/// and the active one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Preset {
    pub id: PresetId,
    /// Unique regardless of the case, like the name of a profile.
    pub name: ProfileName,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    /// The order of the tabs as the user arranged them; see `arrange`.
    #[serde(default)]
    pub tab_order: Vec<ProfileId>,
    /// May point to a profile deleted since - the UI falls back to the first tab.
    #[serde(default)]
    pub active_profile: Option<ProfileId>,
}

impl Preset {
    pub fn new(name: ProfileName) -> Self {
        Self {
            id: PresetId::new(),
            name,
            created_at: OffsetDateTime::now_utc(),
            tab_order: Vec::new(),
            active_profile: None,
        }
    }
}

impl Record for Preset {
    type Id = PresetId;
    const FORMAT_VERSION: u32 = 1;

    fn id(&self) -> PresetId {
        self.id
    }

    fn created_at(&self) -> OffsetDateTime {
        self.created_at
    }
}
