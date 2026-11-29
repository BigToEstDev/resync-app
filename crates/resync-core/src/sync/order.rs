//! The order of the work of a sync: what is done to which node, and how much of it there is.

use serde::Serialize;

use super::Selection;
use crate::diff::{Action, DiffNode, DiffTree, NodeId, NodeKind, Side};

/// The side the steps are done on. The destination only, for now: the actions of a two-way tree on the
/// source are not planned.
pub(crate) const TARGET: Side = Side::Destination;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Op {
    /// The node in the destination is taken away as the profile says - a file, or a folder with all it
    /// holds.
    Remove,
    CreateFolder,
    Copy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Step {
    pub node: NodeId,
    pub op: Op,
    /// The changed nodes the step does - a whole folder removed is its content too.
    pub items: u64,
    /// The bytes it copies.
    pub bytes: u64,
}

/// How much a sync does: the changed nodes and the bytes to copy.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Totals {
    pub items: u64,
    pub bytes: u64,
}

/// The removals go first - a file in place of a folder needs the folder gone; then the folders are
/// created before what goes into them.
#[derive(Debug, Default)]
pub(crate) struct Plan {
    pub removals: Vec<Step>,
    pub additions: Vec<Step>,
}

impl Plan {
    pub fn new(tree: &DiffTree, selection: &Selection) -> Self {
        let mut plan = Self::default();
        let walk = Walk { tree, selection };
        walk.removals(NodeId::ROOT, &mut plan.removals);
        walk.additions(NodeId::ROOT, &mut plan.additions);
        plan
    }

    pub fn totals(&self) -> Totals {
        self.steps().fold(Totals::default(), |totals, step| Totals {
            items: totals.items + step.items,
            bytes: totals.bytes + step.bytes,
        })
    }

    pub fn steps(&self) -> impl Iterator<Item = &Step> {
        self.removals.iter().chain(&self.additions)
    }

    pub fn is_empty(&self) -> bool {
        self.removals.is_empty() && self.additions.is_empty()
    }
}

/// How much the included part of a diff syncs - for the UI, before the run.
pub fn totals(tree: &DiffTree, selection: &Selection) -> Totals {
    Plan::new(tree, selection).totals()
}

/// An update that puts a file where a folder is, or a folder where a file is: the old one is removed
/// first.
pub(crate) fn replaces_kind(node: &DiffNode) -> bool {
    matches!(node.action, Action::Update { .. }) && node.kinds_differ()
}

struct Walk<'a> {
    tree: &'a DiffTree,
    selection: &'a Selection,
}

impl Walk<'_> {
    /// Changed and unchecked - an excluded node has nothing included below it either.
    fn skipped(&self, id: NodeId) -> bool {
        self.tree.nodes()[id.index()].is_changed() && !self.selection.is_included(self.tree, id)
    }

    fn removals(&self, folder: NodeId, out: &mut Vec<Step>) {
        let nodes = self.tree.nodes();
        for &id in &nodes[folder.index()].children {
            let node = &nodes[id.index()];
            if self.skipped(id) {
                continue;
            }
            match (&node.action, node.kind) {
                // Whole - only with nothing left out or skipped inside: those stay where they are
                (Action::Delete { side: TARGET }, NodeKind::Folder) => {
                    if self.selection.excluded_below(id) == 0 && node.changes.skip == 0 {
                        out.push(step(id, Op::Remove, 1 + node.changes.changed(), 0));
                        continue;
                    }
                }
                (Action::Delete { side: TARGET }, _) => {
                    out.push(step(id, Op::Remove, 1, 0));
                    continue;
                }
                // Counted by its addition
                (Action::Update { side: TARGET }, _) if replaces_kind(node) => {
                    out.push(step(id, Op::Remove, 0, 0));
                }
                _ => {}
            }
            // An update inside may remove too: a file in place of a folder
            if node.changes.delete + node.changes.update > 0 {
                self.removals(id, out);
            }
        }
    }

    fn additions(&self, folder: NodeId, out: &mut Vec<Step>) {
        let nodes = self.tree.nodes();
        for &id in &nodes[folder.index()].children {
            let node = &nodes[id.index()];
            if self.skipped(id) {
                continue;
            }
            if matches!(
                node.action,
                Action::Add { side: TARGET } | Action::Update { side: TARGET }
            ) {
                match node.kind {
                    NodeKind::Folder => out.push(step(id, Op::CreateFolder, 1, 0)),
                    NodeKind::File => {
                        let bytes = node.source.map_or(0, |meta| meta.size);
                        out.push(step(id, Op::Copy, 1, bytes));
                    }
                    NodeKind::Link => {}
                }
            }
            if node.kind == NodeKind::Folder && node.changes.add + node.changes.update > 0 {
                self.additions(id, out);
            }
        }
    }
}

fn step(node: NodeId, op: Op, items: u64, bytes: u64) -> Step {
    Step {
        node,
        op,
        items,
        bytes,
    }
}
