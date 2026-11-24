//! What the sync does with a file it would destroy - one it deletes, or one it replaces.

use serde::{Deserialize, Serialize};

/// Where the deleted and the replaced files of the destination go.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DeletionMode {
    /// Gone for good.
    Permanent,
    /// To the trash of the system.
    #[default]
    Trash,
    /// Moved to the versions folder of the profile.
    Versioning,
}

/// How the files moved to the versions folder are named; the path from the root of the pair is kept.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum VersionNaming {
    /// Only the latest version, under the file's own name.
    Replace,
    /// The time of the sync added to the name: `report 2026-11-24 101500.txt`.
    TimestampFile,
    /// A folder for every sync: `2026-11-24 101500\docs\report.txt`.
    #[default]
    TimestampFolder,
}
