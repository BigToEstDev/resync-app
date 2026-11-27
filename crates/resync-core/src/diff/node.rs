//! A node of the diff tree: one file or folder of the result, with what the sync does to it.

use std::ffi::OsString;
use std::fs::Metadata;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize, Serializer};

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

/// What is compared of a file: its size and when it was last modified.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileMeta {
    pub size: u64,
    /// `None` where the file system gives no time.
    #[serde(rename = "modifiedMs", serialize_with = "as_unix_ms")]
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

/// What the sync does to a node, the source to the destination.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Action {
    /// Only in the source: copied.
    Add,
    /// Only in the destination: deleted (a mirror).
    Delete,
    /// In both, but another: replaced by the source's - also a file in place of a folder and back.
    Update,
    Unchanged,
    Skip(SkipReason),
}

/// How many nodes inside a folder - at any depth - are changed or skipped.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangeCounts {
    pub add: u64,
    pub delete: u64,
    pub update: u64,
    pub skip: u64,
}

impl ChangeCounts {
    pub(crate) fn count(&mut self, action: &Action) {
        match action {
            Action::Add => self.add += 1,
            Action::Delete => self.delete += 1,
            Action::Update => self.update += 1,
            // Not a problem to look at: the user chose it
            Action::Skip(SkipReason::Filtered) | Action::Unchanged => {}
            Action::Skip(_) => self.skip += 1,
        }
    }

    /// The changed ones only - without the skipped.
    pub(crate) fn changed_only(self) -> Self {
        Self { skip: 0, ..self }
    }

    /// `other` taken away, kind by kind - never below zero.
    pub(crate) fn without(self, other: ChangeCounts) -> Self {
        Self {
            add: self.add.saturating_sub(other.add),
            delete: self.delete.saturating_sub(other.delete),
            update: self.update.saturating_sub(other.update),
            skip: self.skip.saturating_sub(other.skip),
        }
    }

    pub(crate) fn merge(&mut self, other: ChangeCounts) {
        self.add += other.add;
        self.delete += other.delete;
        self.update += other.update;
        self.skip += other.skip;
    }

    /// Added, deleted and updated - what the sync does something to; not the skipped ones.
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
        matches!(self.action, Action::Add | Action::Delete | Action::Update)
    }

    pub fn changes(&self) -> ChangeCounts {
        self.changes
    }

    /// Whether the destination has it as the other kind: a folder in place of a file, a file in place of
    /// a folder. The node is of the source's kind then.
    pub fn other_kind_in_destination(&self) -> bool {
        match self.kind {
            // A folder has no meta of its own: only a file of the destination puts one there
            NodeKind::Folder => self.destination.is_some(),
            // Updated with no file in the destination: a folder was there
            NodeKind::File => self.action == Action::Update && self.destination.is_none(),
            NodeKind::Link => false,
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
