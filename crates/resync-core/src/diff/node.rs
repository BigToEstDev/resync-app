//! A node of the diff tree: one file or folder of the result, with what the sync does to it.

use std::ffi::OsString;
use std::fs::Metadata;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The index of a node in its tree; the root is [`NodeId::ROOT`]. Valid only for the tree it came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NodeId(pub(crate) u32);

impl NodeId {
    pub const ROOT: Self = Self(0);

    pub(crate) fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum NodeKind {
    File,
    Folder,
    /// A symbolic link or a junction: neither followed nor copied.
    Link,
}

/// One of the two folders of a pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Side {
    Source,
    Destination,
}

impl Side {
    pub fn other(self) -> Self {
        match self {
            Self::Source => Self::Destination,
            Self::Destination => Self::Source,
        }
    }
}

/// What is compared of a file: its size and when it was last modified.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileMeta {
    pub size: u64,
    /// `None` where the file system gives no time.
    #[serde(
        rename = "modifiedMs",
        serialize_with = "as_unix_ms",
        deserialize_with = "from_unix_ms"
    )]
    pub modified: Option<SystemTime>,
}

impl From<&Metadata> for FileMeta {
    fn from(metadata: &Metadata) -> Self {
        Self {
            size: metadata.len(),
            modified: metadata.modified().ok(),
        }
    }
}

/// The time as milliseconds since 1970 - a number the UI reads as a date; before 1970 - negative.
fn as_unix_ms<S: Serializer>(time: &Option<SystemTime>, serializer: S) -> Result<S::Ok, S::Error> {
    let ms = time.map(|t| match t.duration_since(UNIX_EPOCH) {
        Ok(after) => i64::try_from(after.as_millis()).unwrap_or(i64::MAX),
        Err(before) => -i64::try_from(before.duration().as_millis()).unwrap_or(i64::MAX),
    });
    ms.serialize(serializer)
}

/// Back from [`as_unix_ms`] - to the millisecond, finer than any comparison of the times.
fn from_unix_ms<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<SystemTime>, D::Error> {
    let ms = Option::<i64>::deserialize(deserializer)?;
    Ok(ms.and_then(|ms| {
        let offset = Duration::from_millis(ms.unsigned_abs());
        if ms >= 0 {
            UNIX_EPOCH.checked_add(offset)
        } else {
            UNIX_EPOCH.checked_sub(offset)
        }
    }))
}

/// Why a node is left as it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "reason", rename_all = "camelCase")]
pub enum SkipReason {
    /// A link on either side: not followed, not copied, not deleted.
    Link,
    /// The entry or the content of the folder could not be read; the message is the system's.
    Unreadable { message: String },
    /// A folder of a filter ([`crate::filter`]), on either side: not looked into, nothing done to it.
    Filtered,
}

/// Why the two-way sync does not know which side to take: the user chooses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ConflictKind {
    /// Changed on both sides since the last sync, not alike.
    BothChanged,
    /// On both sides, not alike, and no last sync knows it: the first sync, or created on both.
    BothNew,
}

/// What the sync does to a node: `side` is where it is done - from the other side. One way it is always
/// the destination.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Action {
    /// Only on the other side: copied to `side`.
    Add {
        side: Side,
    },
    /// Only on `side`: deleted there - a mirror one way, deleted on the other side two ways.
    Delete {
        side: Side,
    },
    /// On both, but another: replaced on `side` by the other side's - also a file in place of a folder
    /// and back.
    Update {
        side: Side,
    },
    /// Two ways: which side to take is not known - nothing is done until the user chooses.
    Conflict {
        kind: ConflictKind,
    },
    Unchanged,
    Skip(SkipReason),
}

impl Action {
    /// The side the action is done on; `None` - nothing is done.
    pub fn side(&self) -> Option<Side> {
        match self {
            Self::Add { side } | Self::Delete { side } | Self::Update { side } => Some(*side),
            Self::Conflict { .. } | Self::Unchanged | Self::Skip(_) => None,
        }
    }
}

/// How many nodes inside a folder - at any depth - are changed, in conflict or skipped.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangeCounts {
    pub add: u64,
    pub delete: u64,
    pub update: u64,
    /// Not synced until the user chooses a side.
    pub conflict: u64,
    pub skip: u64,
    /// The added, deleted and updated by the side they are done on: the same ones as by their kind.
    pub to_source: u64,
    pub to_destination: u64,
}

impl ChangeCounts {
    /// The count of one action.
    pub(crate) fn of(action: &Action) -> Self {
        let mut counts = Self::default();
        counts.count(action);
        counts
    }

    pub(crate) fn count(&mut self, action: &Action) {
        match action {
            Action::Add { .. } => self.add += 1,
            Action::Delete { .. } => self.delete += 1,
            Action::Update { .. } => self.update += 1,
            Action::Conflict { .. } => self.conflict += 1,
            // Not a problem to look at: the user chose it
            Action::Skip(SkipReason::Filtered) | Action::Unchanged => {}
            Action::Skip(_) => self.skip += 1,
        }
        match action.side() {
            Some(Side::Source) => self.to_source += 1,
            Some(Side::Destination) => self.to_destination += 1,
            None => {}
        }
    }

    /// The changed ones only - without the conflicts and the skipped.
    pub(crate) fn changed_only(self) -> Self {
        Self {
            conflict: 0,
            skip: 0,
            ..self
        }
    }

    /// `other` taken away, kind by kind - never below zero.
    pub(crate) fn without(self, other: ChangeCounts) -> Self {
        Self {
            add: self.add.saturating_sub(other.add),
            delete: self.delete.saturating_sub(other.delete),
            update: self.update.saturating_sub(other.update),
            conflict: self.conflict.saturating_sub(other.conflict),
            skip: self.skip.saturating_sub(other.skip),
            to_source: self.to_source.saturating_sub(other.to_source),
            to_destination: self.to_destination.saturating_sub(other.to_destination),
        }
    }

    pub(crate) fn merge(&mut self, other: ChangeCounts) {
        self.add += other.add;
        self.delete += other.delete;
        self.update += other.update;
        self.conflict += other.conflict;
        self.skip += other.skip;
        self.to_source += other.to_source;
        self.to_destination += other.to_destination;
    }

    /// Added, deleted and updated - what the sync does something to; not the conflicts nor the skipped.
    pub fn changed(&self) -> u64 {
        self.add + self.delete + self.update
    }

    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// One file or folder of the result. Serialized as the UI shows it: without the links of the tree, only
/// whether there are children to load.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffNode {
    pub(crate) id: NodeId,
    #[serde(skip)]
    pub(crate) parent: Option<NodeId>,
    /// The name to show; [`Self::os_name`] is the real one, also when it is not valid Unicode.
    pub(crate) name: String,
    #[serde(skip)]
    pub(crate) os_name: OsString,
    pub(crate) kind: NodeKind,
    pub(crate) action: Action,
    /// The file in the source / the destination; `None` for a folder, a link or a missing side.
    pub(crate) source: Option<FileMeta>,
    pub(crate) destination: Option<FileMeta>,
    pub(crate) changes: ChangeCounts,
    #[serde(rename = "hasChildren", serialize_with = "has_any")]
    pub(crate) children: Vec<NodeId>,
    /// Two ways: the conflict the node was built with - kept when a side is chosen, to go back to it.
    pub(crate) conflict: Option<ConflictKind>,
}

fn has_any<S: Serializer>(children: &[NodeId], serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_bool(!children.is_empty())
}

impl DiffNode {
    pub fn id(&self) -> NodeId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn kind(&self) -> NodeKind {
        self.kind
    }

    pub fn action(&self) -> &Action {
        &self.action
    }

    /// Added, deleted or updated itself - the sync does something to it.
    pub fn is_changed(&self) -> bool {
        self.action.side().is_some()
    }

    /// The file on a side; `None` for a folder, a link or nothing there.
    pub fn meta(&self, side: Side) -> Option<FileMeta> {
        match side {
            Side::Source => self.source,
            Side::Destination => self.destination,
        }
    }

    pub fn changes(&self) -> ChangeCounts {
        self.changes
    }

    /// The conflict it was built with, a side chosen or not.
    pub fn conflict(&self) -> Option<ConflictKind> {
        self.conflict
    }

    /// Whether the two sides have it as different kinds: a folder on one, a file on the other. The node
    /// is of the kind of the side copied from then; in a conflict - a folder.
    pub fn kinds_differ(&self) -> bool {
        match (self.kind, &self.action) {
            // A folder has no meta of its own: only a file of a side puts one there
            (NodeKind::Folder, _) => self.source.is_some() || self.destination.is_some(),
            // Updated with no file on its side: a folder was there
            (NodeKind::File, Action::Update { side }) => self.meta(*side).is_none(),
            (NodeKind::File | NodeKind::Link, _) => false,
        }
    }

    /// Whether the node is in the tree when the unchanged ones are hidden: changed itself, or a folder
    /// with changes inside.
    pub fn has_changes(&self) -> bool {
        // A folder of a filter is shown with the unchanged ones: wherever it is, not only at the top
        !matches!(
            self.action,
            Action::Unchanged | Action::Skip(SkipReason::Filtered)
        ) || !self.changes.is_empty()
    }
}
