//! Matching the two scanned folders into one tree of the result, a mirror of the source.

use std::cmp::Ordering;
use std::ffi::OsString;

use super::scan::{ScanDir, ScanEntry, ScanKind};
use super::{
    Action, ChangeCounts, Comparer, DiffNode, DiffTree, FileMeta, NodeId, NodeKind, Roots,
    SkipReason,
};

/// Builds the tree of a source and a destination - `None` if it does not exist yet.
pub(super) fn merge(
    source: ScanDir,
    destination: Option<ScanDir>,
    comparer: &dyn Comparer,
    roots: Roots,
) -> DiffTree {
    let mut merger = Merger {
        comparer,
        nodes: Vec::new(),
    };
    let root = merger.push(None, OsString::new(), &Shape::folder(Action::Unchanged));
    let changes = merger.merge_children(root, Some(source), destination);
    merger.nodes[root.index()].changes = changes;
    DiffTree::new(merger.nodes, roots)
}

/// A node before it is in the tree, and what of its sides is still to be matched below it.
struct Shape {
    kind: NodeKind,
    action: Action,
    source: Option<FileMeta>,
    destination: Option<FileMeta>,
    below: Option<(Option<ScanDir>, Option<ScanDir>)>,
}

impl Shape {
    fn folder(action: Action) -> Self {
        Self {
            kind: NodeKind::Folder,
            action,
            source: None,
            destination: None,
            below: None,
        }
    }

    fn file(action: Action, source: Option<FileMeta>, destination: Option<FileMeta>) -> Self {
        Self {
            kind: NodeKind::File,
            action,
            source,
            destination,
            below: None,
        }
    }

    fn skip(kind: NodeKind, reason: SkipReason) -> Self {
        Self {
            kind,
            ..Self::folder(Action::Skip(reason))
        }
    }

    fn below(mut self, source: Option<ScanDir>, destination: Option<ScanDir>) -> Self {
        self.below = Some((source, destination));
        self
    }
}

struct Merger<'a> {
    comparer: &'a dyn Comparer,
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
        });
        id
    }

    /// Matches the content of a folder on both sides; returns the counts of everything below it.
    fn merge_children(
        &mut self,
        parent: NodeId,
        source: Option<ScanDir>,
        destination: Option<ScanDir>,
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
            let (id, below) = self.merge_entry(parent, source, destination);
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
    ) -> (NodeId, ChangeCounts) {
        // The source's spelling of the name, as the destination will have it
        let (name, source, destination) = match (source, destination) {
            (Some(s), d) => (s.name, Some(s.kind), d.map(|d| d.kind)),
            (None, Some(d)) => (d.name, None, Some(d.kind)),
            (None, None) => unreachable!("an entry is on one side at least"),
        };
        let mut shape = self.shape(source, destination);
        let below = shape.below.take();

        let id = self.push(Some(parent), name, &shape);
        let changes = match below {
            Some((source, destination)) => self.merge_children(id, source, destination),
            None => ChangeCounts::default(),
        };
        self.nodes[id.index()].changes = changes;
        (id, changes)
    }

    fn shape(&self, source: Option<ScanKind>, destination: Option<ScanKind>) -> Shape {
        use ScanKind::{Dir, File, Filtered, Link, Unreadable};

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

            (Some(File(s)), None) => Shape::file(Action::Add, Some(s), None),
            (None, Some(File(d))) => Shape::file(Action::Delete, None, Some(d)),
            (Some(File(s)), Some(File(d))) => {
                let action = if self.comparer.is_same(&s, &d) {
                    Action::Unchanged
                } else {
                    Action::Update
                };
                Shape::file(action, Some(s), Some(d))
            }
            // A file in place of a folder: the folder goes with all it holds
            (Some(File(s)), Some(Dir(_))) => Shape::file(Action::Update, Some(s), None),

            (Some(Dir(s)), None) => Shape::folder(Action::Add).below(Some(s), None),
            (None, Some(Dir(d))) => Shape::folder(Action::Delete).below(None, Some(d)),
            (Some(Dir(s)), Some(Dir(d))) => {
                Shape::folder(Action::Unchanged).below(Some(s), Some(d))
            }
            // A folder in place of a file: all its content is new
            (Some(Dir(s)), Some(File(d))) => Shape {
                destination: Some(d),
                ..Shape::folder(Action::Update)
            }
            .below(Some(s), None),

            (None, None) => unreachable!("an entry is on one side at least"),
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

fn node_kind(is_dir: bool) -> NodeKind {
    if is_dir {
        NodeKind::Folder
    } else {
        NodeKind::File
    }
}
