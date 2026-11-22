//! What of a diff the sync leaves out: the nodes the user unchecked, on top of the tree that never
//! changes.

use serde::Serialize;

use crate::diff::{DiffTree, NodeId};

/// The state of a node's checkbox - of the node itself and all it holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CheckState {
    Included,
    Excluded,
    /// Some of what is inside is left out, some is not.
    Partial,
}

/// The excluded nodes of one diff - only for the next run, kept nowhere.
///
/// Holds that an excluded node has nothing included below it: excluding a node excludes all it holds,
/// including one includes the folders above it, and a changed folder whose content is all excluded is
/// excluded itself - so that its own action (creating, deleting it) is never left without its content.
#[derive(Debug, Clone)]
pub struct Selection {
    excluded: Vec<bool>,
    /// The excluded changed nodes at any depth below each node.
    excluded_below: Vec<u64>,
}

impl Selection {
    /// Nothing excluded.
    pub fn new(tree: &DiffTree) -> Self {
        let len = tree.nodes().len();
        Self {
            excluded: vec![false; len],
            excluded_below: vec![0; len],
        }
    }

    /// The checkbox of a node; `None` - there is nothing to sync in it (unchanged, skipped) or no such
    /// node.
    pub fn state(&self, tree: &DiffTree, id: NodeId) -> Option<CheckState> {
        let node = tree.node(id)?;
        let own = u64::from(node.is_changed());
        let total = node.changes().changed() + own;
        if total == 0 {
            return None;
        }
        let excluded = self.excluded_below[id.index()] + u64::from(self.excluded[id.index()]);
        Some(match excluded {
            0 => CheckState::Included,
            n if n == total => CheckState::Excluded,
            _ => CheckState::Partial,
        })
    }

    /// Whether the sync does the node's own action.
    pub fn is_included(&self, tree: &DiffTree, id: NodeId) -> bool {
        tree.node(id).is_some_and(|node| node.is_changed()) && !self.excluded[id.index()]
    }

    /// The excluded changed nodes below a node.
    pub(crate) fn excluded_below(&self, id: NodeId) -> u64 {
        self.excluded_below[id.index()]
    }

    /// Unchecks an included node, checks an excluded or a partly excluded one - with all it holds.
    /// `false` - nothing to toggle.
    pub fn toggle(&mut self, tree: &DiffTree, id: NodeId) -> bool {
        let Some(state) = self.state(tree, id) else {
            return false;
        };
        let exclude = state == CheckState::Included;
        let before = self.excluded_below[id.index()] + u64::from(self.excluded[id.index()]);
        self.set_subtree(tree, id, exclude);
        let after = self.excluded_below[id.index()] + u64::from(self.excluded[id.index()]);
        self.add_above(tree, id, after as i64 - before as i64);
        self.settle_above(tree, id, exclude);
        true
    }

    /// Sets every changed node of the subtree and the counts below them.
    fn set_subtree(&mut self, tree: &DiffTree, id: NodeId, exclude: bool) {
        let nodes = tree.nodes();
        let mut stack = vec![id];
        while let Some(current) = stack.pop() {
            let node = &nodes[current.index()];
            self.excluded[current.index()] = exclude && node.is_changed();
            self.excluded_below[current.index()] =
                if exclude { node.changes().changed() } else { 0 };
            stack.extend(node.children.iter().copied());
        }
    }

    /// Keeps the rule for the folders above a toggled node: one included inside - the folder is
    /// included; all excluded inside - a changed folder is excluded too.
    fn settle_above(&mut self, tree: &DiffTree, id: NodeId, excluded: bool) {
        let nodes = tree.nodes();
        let mut current = nodes[id.index()].parent;
        while let Some(folder) = current {
            let node = &nodes[folder.index()];
            let i = folder.index();
            if node.is_changed() {
                let all_below = self.excluded_below[i] == node.changes().changed();
                let should = excluded && all_below;
                if self.excluded[i] != should {
                    self.excluded[i] = should;
                    self.add_above(tree, folder, if should { 1 } else { -1 });
                }
            }
            current = node.parent;
        }
    }

    /// Adds `delta` to the excluded count of every folder above a node.
    fn add_above(&mut self, tree: &DiffTree, id: NodeId, delta: i64) {
        if delta == 0 {
            return;
        }
        let nodes = tree.nodes();
        let mut current = nodes[id.index()].parent;
        while let Some(folder) = current {
            let count = &mut self.excluded_below[folder.index()];
            *count = count.saturating_add_signed(delta);
            current = nodes[folder.index()].parent;
        }
    }
}
