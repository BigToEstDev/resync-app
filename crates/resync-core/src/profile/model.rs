use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use super::id::uuid_id;
use super::store::Record;
use super::{PresetId, ProfileName, SyncPair};

uuid_id!(
    /// The id of a profile; also the name of its file.
    ProfileId
);

/// A sync profile: one tab of the app - its name, what it syncs and the preset it is in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: ProfileId,
    pub preset_id: PresetId,
    pub name: ProfileName,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    /// Absent in a file written before the card - then empty, one way.
    #[serde(default)]
    pub sync: SyncPair,
}

impl Profile {
    pub fn new(preset_id: PresetId, name: ProfileName) -> Self {
        Self {
            id: ProfileId::new(),
            preset_id,
            name,
            created_at: OffsetDateTime::now_utc(),
            sync: SyncPair::default(),
        }
    }
}

impl Record for Profile {
    type Id = ProfileId;
    /// 2 - with `presetId`; a file of 1 is given one by `migrate`.
    const FORMAT_VERSION: u32 = 2;

    fn id(&self) -> ProfileId {
        self.id
    }

    fn created_at(&self) -> OffsetDateTime {
        self.created_at
    }
}
