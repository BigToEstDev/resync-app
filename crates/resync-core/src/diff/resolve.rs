//! Choosing the side of a conflict: the node keeps that side's version - it replaces the other one - or
//! goes back to the conflict.

use std::io;
use std::path::PathBuf;
use std::sync::atomic::AtomicU64;

use thiserror::Error;

use super::merge::graft;
use super::scan::{ScanDir, scan};
use super::{
    Action, ChangeCounts, Comparer, DiffError, DiffNode, DiffTree, NodeId, NodeKind, Side,
};
use crate::cancel::CancelToken;
use crate::filter::{FilterRules, SideFilter};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ResolveError {
    #[error("no such node")]
    NoSuchNode,
    #[error("the node is not a conflict")]
    NotConflict,
    /// The folder of the side chosen is to be read first: [`DiffTree::folder_to_scan`].
    #[error("the folder of the side chosen is not read")]
    FolderNotScanned,
}

/// The content of the folder of a conflict, read for the choice of its side.
#[derive(Debug)]
pub struct ScannedFolder(ScanDir);

impl DiffTree {
    /// A conflict of a file and a folder, the folder's side `winner` chosen: the folder is to be read
    /// first ([`Self::scan_folder`]) - its content is not in the tree. `None` - nothing to read.
    pub fn folder_to_scan(&self, id: NodeId, winner: Side) -> Option<PathBuf> {
        let node = self.node(id)?;
        let needs = node.conflict.is_some() && !both_files(node) && node.meta(winner).is_none();
        if needs {
            self.path_in(self.roots().of(winner), id)
        } else {
            None
        }
    }

    /// Reads the folder of the node on `side`; what the filters hold - `global` and the pair's `own` - is
    /// left out as at the build.
    pub fn scan_folder(
        &self,
        id: NodeId,
        side: Side,
        global: &FilterRules,
        own: &FilterRules,
        cancel: &CancelToken,
    ) -> Result<ScannedFolder, DiffError> {
        let root = self.roots().of(side);
        let path = self
            .path_in(root, id)
            .ok_or_else(|| DiffError::Unreadable {
                path: root.to_path_buf(),
                source: io::ErrorKind::NotFound.into(),
            })?;
        let filter = SideFilter::new(root, global, own);
        let stop = || cancel.is_cancelled();
        let dir = scan(&path, root, &filter, &stop, &AtomicU64::new(0))?;
        Ok(ScannedFolder(dir))
    }

    /// Keeps the version of `winner` of the conflict `id`; `None` - back to the conflict. A folder chosen
    /// over a file needs its content - `folder`: all of it is added on the file's side. The counts of the
    /// folders above follow.
    pub(crate) fn resolve(
        &mut self,
        id: NodeId,
        winner: Option<Side>,
        folder: Option<ScannedFolder>,
        comparer: &dyn Comparer,
    ) -> Result<(), ResolveError> {
        let node = self.node(id).ok_or(ResolveError::NoSuchNode)?;
        let kind = node.conflict.ok_or(ResolveError::NotConflict)?;
        let files = both_files(node);
        let before = with_below(node);
        let (action, node_kind, below) = match winner {
            None => (
                Action::Conflict { kind },
                if files {
                    NodeKind::File
                } else {
                    NodeKind::Folder
                },
                None,
            ),
            Some(winner) => {
                let action = Action::Update {
                    side: winner.other(),
                };
                if files || node.meta(winner).is_some() {
                    (action, NodeKind::File, None)
                } else {
                    let ScannedFolder(dir) = folder.ok_or(ResolveError::FolderNotScanned)?;
                    (action, NodeKind::Folder, Some((winner, dir)))
                }
            }
        };

        let nodes = self.nodes_mut();
        let node = &mut nodes[id.index()];
        node.action = action;
        node.kind = node_kind;
        // What an earlier choice of the folder put below stays unused in the list
        node.children.clear();
        node.changes = ChangeCounts::default();
        if let Some((winner, dir)) = below {
            nodes[id.index()].changes = graft(nodes, id, winner, dir, comparer);
        }

        let node = &nodes[id.index()];
        let after = with_below(node);
        let mut current = node.parent;
        while let Some(parent) = current {
            let folder = &mut nodes[parent.index()];
            folder.changes = folder.changes.without(before);
            folder.changes.merge(after);
            current = folder.parent;
        }
        Ok(())
    }
}

/// Two files - not a file and a folder.
fn both_files(node: &DiffNode) -> bool {
    node.source.is_some() && node.destination.is_some()
}

/// What a node counts in the folders above it: itself and all below it.
fn with_below(node: &DiffNode) -> ChangeCounts {
    let mut counts = ChangeCounts::of(&node.action);
    counts.merge(node.changes);
    counts
}
