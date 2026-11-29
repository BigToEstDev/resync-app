//! What of a diff the sync leaves out: the nodes the user unchecked, on top of the tree that never
//! changes.

use serde::Serialize;

use crate::diff::{
    ChangeCounts, Comparer, DiffNode, DiffTree, NodeId, ResolveError, ScannedFolder, Side,
};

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
    /// The excluded changed nodes at any depth below each node, by their action.
    excluded_below: Vec<ChangeCounts>,
}

impl Selection {
    /// Nothing excluded.
    pub fn new(tree: &DiffTree) -> Self {
        let len = tree.nodes().len();
        Self {
            excluded: vec![false; len],
            excluded_below: vec![ChangeCounts::default(); len],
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
        let excluded = self.excluded_count(id);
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
        self.excluded_below[id.index()].changed()
    }

    /// What below a node the sync does: its counts without the excluded; the skipped as they are. `None` -
    /// no such node.
    pub fn included_changes(&self, tree: &DiffTree, id: NodeId) -> Option<ChangeCounts> {
        let node = tree.node(id)?;
        Some(node.changes().without(self.excluded_below[id.index()]))
    }

    /// The excluded changed nodes of the subtree of a node - it too.
    fn excluded_count(&self, id: NodeId) -> u64 {
        self.excluded_below[id.index()].changed() + u64::from(self.excluded[id.index()])
    }

    /// The excluded of the subtree of a node, by their action - it too.
    fn excluded_counts(&self, tree: &DiffTree, id: NodeId) -> ChangeCounts {
        let mut counts = self.excluded_below[id.index()];
        if self.excluded[id.index()] {
            counts.merge(own(&tree.nodes()[id.index()]));
        }
        counts
    }

    /// Unchecks an included node, checks an excluded or a partly excluded one - with all it holds.
    /// `false` - nothing to toggle.
    pub fn toggle(&mut self, tree: &DiffTree, id: NodeId) -> bool {
        let Some(state) = self.state(tree, id) else {
            return false;
        };
        self.set(tree, id, state == CheckState::Included);
        true
    }

    /// Chooses the side of the conflict `id` - `None`: back to the conflict ([`DiffTree::resolve`]). The
    /// node is included with all it holds; a changed folder above it whose changed content is all
    /// excluded is excluded, as after a toggle.
    pub fn resolve(
        &mut self,
        tree: &mut DiffTree,
        id: NodeId,
        winner: Option<Side>,
        folder: Option<ScannedFolder>,
        comparer: &dyn Comparer,
    ) -> Result<(), ResolveError> {
        let node = tree.node(id).ok_or(ResolveError::NoSuchNode)?;
        if node.conflict().is_none() {
            return Err(ResolveError::NotConflict);
        }
        let needs_folder = winner.is_some_and(|side| tree.folder_to_scan(id, side).is_some());
        if needs_folder && folder.is_none() {
            return Err(ResolveError::FolderNotScanned);
        }
        // What an earlier choice made is gone with it: nothing of it stays excluded
        if matches!(
            self.state(tree, id),
            Some(CheckState::Excluded | CheckState::Partial)
        ) {
            self.set(tree, id, false);
        }
        tree.resolve(id, winner, folder, comparer)?;
        let len = tree.nodes().len();
        self.excluded.resize(len, false);
        self.excluded_below.resize(len, ChangeCounts::default());
        self.settle_above(tree, id, true);
        Ok(())
    }

    /// Excludes or includes a node with all it holds, keeping the rule for the folders above it.
    fn set(&mut self, tree: &DiffTree, id: NodeId, exclude: bool) {
        let before = self.excluded_counts(tree, id);
        self.set_subtree(tree, id, exclude);
        let after = self.excluded_counts(tree, id);
        self.change_above(tree, id, after, before);
        self.settle_above(tree, id, exclude);
    }

    /// Sets every changed node of the subtree and the counts below them.
    fn set_subtree(&mut self, tree: &DiffTree, id: NodeId, exclude: bool) {
        let nodes = tree.nodes();
        let mut stack = vec![id];
        while let Some(current) = stack.pop() {
            let node = &nodes[current.index()];
            self.excluded[current.index()] = exclude && node.is_changed();
            self.excluded_below[current.index()] = if exclude {
                node.changes().changed_only()
            } else {
                ChangeCounts::default()
            };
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
                let all_below = self.excluded_below[i].changed() == node.changes().changed();
                let should = excluded && all_below;
                if self.excluded[i] != should {
                    self.excluded[i] = should;
                    let (add, take) = if should {
                        (own(node), ChangeCounts::default())
                    } else {
                        (ChangeCounts::default(), own(node))
                    };
                    self.change_above(tree, folder, add, take);
                }
            }
            current = node.parent;
        }
    }

    /// Changes the excluded counts of every folder above a node: `add` more, `take` fewer.
    fn change_above(&mut self, tree: &DiffTree, id: NodeId, add: ChangeCounts, take: ChangeCounts) {
        if add == take {
            return;
        }
        let nodes = tree.nodes();
        let mut current = nodes[id.index()].parent;
        while let Some(folder) = current {
            let counts = &mut self.excluded_below[folder.index()];
            *counts = counts.without(take);
            counts.merge(add);
            current = nodes[folder.index()].parent;
        }
    }
}

/// A node's own action as a count - nothing for an unchanged or a skipped one.
fn own(node: &DiffNode) -> ChangeCounts {
    let mut counts = ChangeCounts::default();
    if node.is_changed() {
        counts.count(node.action());
    }
    counts
}
