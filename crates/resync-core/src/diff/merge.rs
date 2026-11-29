//! Matching the two scanned folders into one tree of the result: one way - a mirror of the source; two
//! ways - by the rules of [`super::two_way`].

use std::cmp::Ordering;
use std::ffi::OsString;

use super::scan::{ScanDir, ScanEntry, ScanKind};
use super::two_way;
use super::{
    Action, ChangeCounts, Comparer, DiffNode, DiffTree, FileMeta, NodeId, NodeKind, Roots, Side,
    SkipReason,
};
use crate::baseline::{BaseDir, BaseEntry};
use crate::profile::SyncDirection;

/// Which way the files go - and, two ways, the baseline of the last sync: `None` - the first one.
#[derive(Debug, Clone, Copy)]
pub(super) enum Way<'b> {
    One,
    Two(Option<&'b BaseDir>),
}

/// Builds the tree of a source and a destination - `None` if it does not exist yet.
pub(super) fn merge(
    source: ScanDir,
    destination: Option<ScanDir>,
    comparer: &dyn Comparer,
    roots: Roots,
    way: Way<'_>,
) -> DiffTree {
    let (direction, base) = match way {
        Way::One => (SyncDirection::OneWay, None),
        Way::Two(base) => (SyncDirection::TwoWay, base),
    };
    let two_way = direction == SyncDirection::TwoWay;
    let mut merger = Merger {
        comparer,
        two_way,
        nodes: Vec::new(),
    };
    let root = merger.push(None, OsString::new(), &Shape::folder(Action::Unchanged));
    let changes = merger.merge_children(root, Some(source), destination, base);
    merger.nodes[root.index()].changes = changes;
    DiffTree::new(merger.nodes, roots, direction)
}

/// The content of a folder of `side` as the children of `parent` - a node of `nodes` with none: two
/// ways, each copied to the other side. Returns their counts.
pub(super) fn graft(
    nodes: &mut Vec<DiffNode>,
    parent: NodeId,
    side: Side,
    dir: ScanDir,
    comparer: &dyn Comparer,
) -> ChangeCounts {
    let mut merger = Merger {
        comparer,
        two_way: true,
        nodes: std::mem::take(nodes),
    };
    let (source, destination) = on_side(side, dir);
    let changes = merger.merge_children(parent, source, destination, None);
    *nodes = merger.nodes;
    changes
}

/// An entry of a side that is synced: not a link, not of the filter, read.
pub(super) enum Entry {
    File(FileMeta),
    Dir(ScanDir),
}

impl Entry {
    pub(super) fn meta(&self) -> Option<FileMeta> {
        match self {
            Self::File(meta) => Some(*meta),
            Self::Dir(_) => None,
        }
    }
}

/// `value` on `side`, nothing on the other: as (the source, the destination).
pub(super) fn on_side<T>(side: Side, value: T) -> (Option<T>, Option<T>) {
    match side {
        Side::Source => (Some(value), None),
        Side::Destination => (None, Some(value)),
    }
}

/// What of the sides is still to be matched below a folder, and the baseline of it.
pub(super) struct Below<'b> {
    source: Option<ScanDir>,
    destination: Option<ScanDir>,
    base: Option<&'b BaseDir>,
}

/// A node before it is in the tree.
pub(super) struct Shape<'b> {
    pub kind: NodeKind,
    pub action: Action,
    pub source: Option<FileMeta>,
    pub destination: Option<FileMeta>,
    pub below: Option<Below<'b>>,
    /// A folder deleted on one side: added back there instead when something inside is to be added -
    /// changed or created since the last sync on the side it is still on.
    pub restore: Option<Side>,
}

impl<'b> Shape<'b> {
    pub(super) fn folder(action: Action) -> Self {
        Self {
            kind: NodeKind::Folder,
            action,
            source: None,
            destination: None,
            below: None,
            restore: None,
        }
    }

    pub(super) fn file(
        action: Action,
        source: Option<FileMeta>,
        destination: Option<FileMeta>,
    ) -> Self {
        Self {
            kind: NodeKind::File,
            source,
            destination,
            ..Self::folder(action)
        }
    }

    fn skip(kind: NodeKind, reason: SkipReason) -> Self {
        Self {
            kind,
            ..Self::folder(Action::Skip(reason))
        }
    }

    /// The entry of one side: a file with its meta there, or a folder with its content below.
    pub(super) fn of(side: Side, entry: Entry, action: Action, base: Option<&'b BaseDir>) -> Self {
        match entry {
            Entry::File(meta) => {
                let (source, destination) = on_side(side, meta);
                Self::file(action, source, destination)
            }
            Entry::Dir(dir) => {
                let (source, destination) = on_side(side, dir);
                Self::folder(action).below(source, destination, base)
            }
        }
    }

    pub(super) fn below(
        mut self,
        source: Option<ScanDir>,
        destination: Option<ScanDir>,
        base: Option<&'b BaseDir>,
    ) -> Self {
        self.below = Some(Below {
            source,
            destination,
            base,
        });
        self
    }
}

struct Merger<'a> {
    comparer: &'a dyn Comparer,
    two_way: bool,
    nodes: Vec<DiffNode>,
}

impl Merger<'_> {
    fn push(&mut self, parent: Option<NodeId>, os_name: OsString, shape: &Shape) -> NodeId {
        let id = NodeId(u32::try_from(self.nodes.len()).expect("fewer than 4 billion entries"));
        self.nodes.push(DiffNode {
            id,
            parent,
            name: os_name.to_string_lossy().into_owned(),
            os_name,
            kind: shape.kind,
            action: shape.action.clone(),
            source: shape.source,
            destination: shape.destination,
            changes: ChangeCounts::default(),
            children: Vec::new(),
            conflict: match shape.action {
                Action::Conflict { kind } => Some(kind),
                _ => None,
            },
        });
        id
    }

    /// Matches the content of a folder on both sides; returns the counts of everything below it.
    fn merge_children(
        &mut self,
        parent: NodeId,
        source: Option<ScanDir>,
        destination: Option<ScanDir>,
        base: Option<&BaseDir>,
    ) -> ChangeCounts {
        let mut source = source.map(|dir| dir.entries).unwrap_or_default();
        let destination = destination.map(|dir| dir.entries).unwrap_or_default();

        let mut pairs: Vec<(Option<ScanEntry>, Option<ScanEntry>)> = destination
            .into_iter()
            .map(|(key, entry)| (source.remove(&key), Some(entry)))
            .collect();
        pairs.extend(source.into_values().map(|entry| (Some(entry), None)));

        let mut changes = ChangeCounts::default();
        let mut children = Vec::with_capacity(pairs.len());
        for (source, destination) in pairs {
            let (id, below) = self.merge_entry(parent, source, destination, base);
            changes.count(&self.nodes[id.index()].action);
            changes.merge(below);
            children.push(id);
        }
        children.sort_by(|a, b| self.order(*a, *b));
        self.nodes[parent.index()].children = children;
        changes
    }

    fn merge_entry(
        &mut self,
        parent: NodeId,
        source: Option<ScanEntry>,
        destination: Option<ScanEntry>,
        base: Option<&BaseDir>,
    ) -> (NodeId, ChangeCounts) {
        // The source's spelling of the name, as the destination will have it
        let (name, source, destination) = match (source, destination) {
            (Some(s), d) => (s.name, Some(s.kind), d.map(|d| d.kind)),
            (None, Some(d)) => (d.name, None, Some(d.kind)),
            (None, None) => unreachable!("an entry is on one side at least"),
        };
        let base = base.and_then(|dir| dir.get(&name));
        let mut shape = self.shape(source, destination, base);
        let below = shape.below.take();

        let id = self.push(Some(parent), name, &shape);
        let changes = match below {
            Some(below) => self.merge_children(id, below.source, below.destination, below.base),
            None => ChangeCounts::default(),
        };
        if let Some(side) = shape.restore
            && changes.add > 0
        {
            self.nodes[id.index()].action = Action::Add { side };
        }
        self.nodes[id.index()].changes = changes;
        (id, changes)
    }

    fn shape<'b>(
        &self,
        source: Option<ScanKind>,
        destination: Option<ScanKind>,
        base: Option<&'b BaseEntry>,
    ) -> Shape<'b> {
        use ScanKind::{Filtered, Link, Unreadable};

        match (source, destination) {
            // Whatever the other side has: nothing is done to it
            (Some(Filtered { is_dir }), _) | (_, Some(Filtered { is_dir })) => {
                Shape::skip(node_kind(is_dir), SkipReason::Filtered)
            }
            (Some(Unreadable { is_dir, message }), _)
            | (_, Some(Unreadable { is_dir, message })) => {
                Shape::skip(node_kind(is_dir), SkipReason::Unreadable { message })
            }
            (Some(Link), _) | (_, Some(Link)) => Shape::skip(NodeKind::Link, SkipReason::Link),
            (source, destination) => {
                let (source, destination) = (source.map(entry), destination.map(entry));
                if self.two_way {
                    two_way::shape(self.comparer, source, destination, base)
                } else {
                    one_way(self.comparer, source, destination)
                }
            }
        }
    }

    /// Folders first, then by name - in any case, then as written.
    fn order(&self, a: NodeId, b: NodeId) -> Ordering {
        let (a, b) = (&self.nodes[a.index()], &self.nodes[b.index()]);
        (a.kind != NodeKind::Folder)
            .cmp(&(b.kind != NodeKind::Folder))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.name.cmp(&b.name))
    }
}

/// A kind of a side that is synced - the others are skipped before.
fn entry(kind: ScanKind) -> Entry {
    match kind {
        ScanKind::File(meta) => Entry::File(meta),
        ScanKind::Dir(dir) => Entry::Dir(dir),
        ScanKind::Link | ScanKind::Filtered { .. } | ScanKind::Unreadable { .. } => {
            unreachable!("skipped before")
        }
    }
}

/// The source wins: what is only in the destination is deleted.
fn one_way<'b>(
    comparer: &dyn Comparer,
    source: Option<Entry>,
    destination: Option<Entry>,
) -> Shape<'b> {
    const SIDE: Side = Side::Destination;
    let update = Action::Update { side: SIDE };

    match (source, destination) {
        (Some(s), None) => Shape::of(Side::Source, s, Action::Add { side: SIDE }, None),
        (None, Some(d)) => Shape::of(SIDE, d, Action::Delete { side: SIDE }, None),
        (Some(Entry::File(s)), Some(Entry::File(d))) => {
            let action = if comparer.is_same(&s, &d) {
                Action::Unchanged
            } else {
                update
            };
            Shape::file(action, Some(s), Some(d))
        }
        // A file in place of a folder: the folder goes with all it holds
        (Some(Entry::File(s)), Some(Entry::Dir(_))) => Shape::file(update, Some(s), None),
        (Some(Entry::Dir(s)), Some(Entry::Dir(d))) => {
            Shape::folder(Action::Unchanged).below(Some(s), Some(d), None)
        }
        // A folder in place of a file: all its content is new
        (Some(Entry::Dir(s)), Some(Entry::File(d))) => Shape {
            destination: Some(d),
            ..Shape::folder(update)
        }
        .below(Some(s), None, None),
        (None, None) => unreachable!("an entry is on one side at least"),
    }
}

fn node_kind(is_dir: bool) -> NodeKind {
    if is_dir {
        NodeKind::Folder
    } else {
        NodeKind::File
    }
}
