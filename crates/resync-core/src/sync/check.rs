//! Whether the disk is still as the diff saw it - before the sync, and before each step of it.

use std::collections::HashSet;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use super::order::{Plan, TARGET, replaces_kind};
use crate::cancel::CancelToken;
use crate::diff::{Action, DiffNode, DiffTree, FileMeta, NodeId, NodeKind};

/// When a node is checked: before anything is done, or after the removals - a file in place of a folder
/// finds the folder gone then.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stage {
    Before,
    AfterRemovals,
}

/// What an entry should be.
#[derive(Debug, Clone, Copy)]
enum Expect {
    Absent,
    Folder,
    File(FileMeta),
}

/// Whether both sides of a node are as the diff saw them, at `stage`.
pub(crate) fn is_as_seen(tree: &DiffTree, id: NodeId, stage: Stage) -> bool {
    let Some(node) = tree.node(id) else {
        return false;
    };
    let roots = tree.roots();
    let side = |root: &Path, expect: Option<Expect>| {
        expect.is_none_or(|expect| {
            tree.path_in(root, id)
                .is_some_and(|path| matches(&path, expect))
        })
    };
    side(&roots.source, source(node)) && side(&roots.destination, destination(node, stage))
}

/// The nodes of the plan that are no longer as the diff saw them; `None` - cancelled.
pub(crate) fn outdated(tree: &DiffTree, plan: &Plan, cancel: &CancelToken) -> Option<u64> {
    let roots = tree.roots();
    let roots_fine = fs::metadata(&roots.source).is_ok_and(|m| m.is_dir())
        && match fs::metadata(&roots.destination) {
            Ok(metadata) => metadata.is_dir(),
            Err(e) => e.kind() == ErrorKind::NotFound,
        };

    let mut changed = HashSet::new();
    if !roots_fine {
        changed.insert(NodeId::ROOT);
    }
    for step in plan.steps() {
        if cancel.is_cancelled() {
            return None;
        }
        if !is_as_seen(tree, step.node, Stage::Before) {
            changed.insert(step.node);
        }
    }
    Some(changed.len() as u64)
}

fn source(node: &DiffNode) -> Option<Expect> {
    match node.action {
        Action::Add { side: TARGET } | Action::Update { side: TARGET } => Some(match node.kind {
            NodeKind::Folder => Expect::Folder,
            _ => Expect::File(node.source?),
        }),
        _ => None,
    }
}

fn destination(node: &DiffNode, stage: Stage) -> Option<Expect> {
    match node.action {
        Action::Add { side: TARGET } => Some(Expect::Absent),
        Action::Update { side: TARGET } if stage == Stage::AfterRemovals && replaces_kind(node) => {
            Some(Expect::Absent)
        }
        // A file in place of a folder: the destination is the folder
        Action::Update { side: TARGET }
            if node.kind == NodeKind::File && node.destination.is_none() =>
        {
            Some(Expect::Folder)
        }
        Action::Update { side: TARGET } => node.destination.map(Expect::File),
        Action::Delete { side: TARGET } => Some(match node.kind {
            NodeKind::Folder => Expect::Folder,
            _ => Expect::File(node.destination?),
        }),
        _ => None,
    }
}

/// Links are not followed: a link where a file was is another entry.
fn matches(path: &Path, expect: Expect) -> bool {
    match (fs::symlink_metadata(path), expect) {
        (Err(e), Expect::Absent) => {
            matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
        }
        (Ok(metadata), Expect::Folder) => metadata.is_dir(),
        (Ok(metadata), Expect::File(meta)) => {
            metadata.is_file() && FileMeta::from(&metadata) == meta
        }
        _ => false,
    }
}
