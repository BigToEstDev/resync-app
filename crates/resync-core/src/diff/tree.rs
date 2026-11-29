//! The diff tree: every node of the result in one list, the UI loads it folder by folder.

use std::path::{Path, PathBuf};

use super::{ChangeCounts, DiffNode, NodeId, Side};
use crate::profile::SyncDirection;

/// The plan of a sync - what happens to each file and folder - and the data of the diff the UI shows.
/// Built by [`super::build`]; the root is the pair of folders itself.
#[derive(Debug, Clone)]
pub struct DiffTree {
    nodes: Vec<DiffNode>,
    roots: Roots,
    direction: SyncDirection,
}

/// The folders the tree was built of - the sync works on these, not on what the profile has now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Roots {
    pub source: PathBuf,
    pub destination: PathBuf,
}

impl Roots {
    pub fn of(&self, side: Side) -> &Path {
        match side {
            Side::Source => &self.source,
            Side::Destination => &self.destination,
        }
    }
}

impl DiffTree {
    pub(super) fn new(nodes: Vec<DiffNode>, roots: Roots, direction: SyncDirection) -> Self {
        debug_assert!(!nodes.is_empty(), "a tree has its root");
        Self {
            nodes,
            roots,
            direction,
        }
    }

    pub fn roots(&self) -> &Roots {
        &self.roots
    }

    /// The way it was built - the sync of it goes only that way.
    pub fn direction(&self) -> SyncDirection {
        self.direction
    }

    pub(super) fn nodes_mut(&mut self) -> &mut Vec<DiffNode> {
        &mut self.nodes
    }

    /// Every node, the root first; a node's index is its [`NodeId`].
    pub(crate) fn nodes(&self) -> &[DiffNode] {
        &self.nodes
    }

    /// The node under `root` of a side: `root` + [`Self::relative_path`].
    pub(crate) fn path_in(&self, root: &Path, id: NodeId) -> Option<PathBuf> {
        self.relative_path(id).map(|relative| root.join(relative))
    }

    pub fn root(&self) -> &DiffNode {
        &self.nodes[NodeId::ROOT.index()]
    }

    /// What changes in all: the counts of the root.
    pub fn summary(&self) -> ChangeCounts {
        self.root().changes
    }

    pub fn node(&self, id: NodeId) -> Option<&DiffNode> {
        self.nodes.get(id.index())
    }

    /// The folder a node is in; `None` for the root or no such node.
    pub fn parent(&self, id: NodeId) -> Option<NodeId> {
        self.node(id)?.parent
    }

    /// The children of a folder in their order - folders first, then by name; without the unchanged ones
    /// unless `with_unchanged`. `None` - no such node.
    pub fn children(&self, id: NodeId, with_unchanged: bool) -> Option<Vec<&DiffNode>> {
        let node = self.node(id)?;
        Some(
            node.children
                .iter()
                .map(|child| &self.nodes[child.index()])
                .filter(|child| with_unchanged || child.has_changes())
                .collect(),
        )
    }

    /// The path of a node from the root of the pair, with the real names; the root - an empty path.
    pub fn relative_path(&self, id: NodeId) -> Option<PathBuf> {
        let mut names = Vec::new();
        let mut current = self.node(id)?;
        while let Some(parent) = current.parent {
            names.push(&current.os_name);
            current = &self.nodes[parent.index()];
        }
        Some(names.into_iter().rev().collect())
    }
}
