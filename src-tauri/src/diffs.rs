//! The diffs of the profiles, in memory only: one per profile - being built, ready with what the user
//! excluded, or being synced.

use std::collections::HashMap;
use std::sync::Arc;

use resync_core::cancel::CancelToken;
use resync_core::diff::{
    ChangeCounts, DiffNode, DiffTree, NodeId, ResolveError, ScannedFolder, Side, TimeSizeComparer,
};
use resync_core::profile::{ProfileId, SyncDirection};
use resync_core::sync::{CheckState, Selection, Totals, mass_deletion, totals};
use serde::{Deserialize, Serialize};

/// A build of a diff; a newer build of the profile makes an older one stale, so a late result of a
/// cancelled build never replaces the diff of the next one. The UI keys what it remembers of a diff (the
/// open folders) by it, and names the diff it syncs with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RunId(u64);

/// Why the diff of a profile cannot be used as asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffsError {
    /// There is no ready diff.
    NotReady,
    /// The UI names a build that is not the profile's current one.
    Stale,
    /// The profile is being synced.
    Busy,
    NoSuchNode,
    /// The version of a conflict is not chosen.
    Resolve(ResolveError),
}

/// A node as the UI shows it: with its checkbox and what below it is synced.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeView {
    #[serde(flatten)]
    pub node: DiffNode,
    /// `None` - nothing to sync in it, no checkbox.
    pub check: Option<CheckState>,
    /// Its `changes` without the excluded.
    pub included: ChangeCounts,
}

impl NodeView {
    /// `selection` - none while synced: nothing changes then, the counts are all of it.
    fn of(tree: &DiffTree, selection: Option<&Selection>, node: &DiffNode) -> Self {
        let id = node.id();
        Self {
            node: node.clone(),
            check: selection.and_then(|s| s.state(tree, id)),
            included: selection
                .and_then(|s| s.included_changes(tree, id))
                .unwrap_or_else(|| node.changes()),
        }
    }
}

/// A ready diff: its root, how much the sync does, its build.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffReady {
    pub root: NodeView,
    pub totals: Totals,
    pub run: RunId,
    /// The way it was built: the tree shows its actions so.
    pub direction: SyncDirection,
}

/// The checkboxes changed by a toggle: of the node and the folders above it; what is inside the node
/// takes the node's state.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Toggled {
    pub nodes: Vec<NodeCheck>,
    pub totals: Totals,
}

/// A conflict with its version chosen - or back to the conflict: the node anew (its children too), the
/// checkboxes and the counts of the folders above it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Resolved {
    pub node: NodeView,
    #[serde(flatten)]
    pub above: Toggled,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeCheck {
    pub id: NodeId,
    pub check: Option<CheckState>,
    pub included: ChangeCounts,
}

/// What a sync of a profile works with.
pub struct SyncJob {
    pub tree: Arc<DiffTree>,
    pub selection: Arc<Selection>,
    pub cancel: CancelToken,
}

enum Slot {
    Building {
        run: RunId,
        cancel: CancelToken,
    },
    Ready {
        run: RunId,
        tree: Arc<DiffTree>,
        selection: Selection,
    },
    /// The tree stays readable while the sync runs; nothing of it changes.
    Syncing {
        run: RunId,
        tree: Arc<DiffTree>,
        cancel: CancelToken,
    },
}

impl Slot {
    fn run(&self) -> RunId {
        match self {
            Self::Building { run, .. } | Self::Ready { run, .. } | Self::Syncing { run, .. } => {
                *run
            }
        }
    }
}

#[derive(Default)]
pub struct Diffs {
    slots: HashMap<ProfileId, Slot>,
    next_run: u64,
}

impl Diffs {
    /// Starts a build of the profile's diff: the one being built is cancelled, the ready one forgotten.
    /// Not while the profile is synced.
    pub fn start(&mut self, profile: ProfileId) -> Result<(RunId, CancelToken), DiffsError> {
        self.not_syncing(profile)?;
        self.discard(profile);
        let run = RunId(self.next_run);
        self.next_run += 1;
        let cancel = CancelToken::new();
        self.slots.insert(
            profile,
            Slot::Building {
                run,
                cancel: cancel.clone(),
            },
        );
        Ok((run, cancel))
    }

    /// Keeps the tree of a build if it is still the profile's current one, nothing excluded; `None` -
    /// it is stale.
    pub fn finish(&mut self, profile: ProfileId, run: RunId, tree: DiffTree) -> Option<DiffReady> {
        if !self.is_current(profile, run) {
            return None;
        }
        let selection = Selection::new(&tree);
        let ready = ready_view(run, &tree, &selection);
        self.slots.insert(
            profile,
            Slot::Ready {
                run,
                tree: Arc::new(tree),
                selection,
            },
        );
        Some(ready)
    }

    /// Forgets a build that failed, if it is still the current one.
    pub fn fail(&mut self, profile: ProfileId, run: RunId) {
        if self.is_current(profile, run) {
            self.slots.remove(&profile);
        }
    }

    /// The ready diff of the profile; `None` while it is built or synced, or when there is none.
    pub fn ready(&self, profile: ProfileId) -> Option<DiffReady> {
        match self.slots.get(&profile)? {
            Slot::Ready {
                run,
                tree,
                selection,
            } => Some(ready_view(*run, tree, selection)),
            _ => None,
        }
    }

    /// The children of a folder with their checkboxes; while synced - without them, nothing changes.
    pub fn children(
        &self,
        profile: ProfileId,
        node: NodeId,
        with_unchanged: bool,
    ) -> Result<Vec<NodeView>, DiffsError> {
        let (tree, selection) = match self.slots.get(&profile) {
            Some(Slot::Ready {
                tree, selection, ..
            }) => (tree, Some(selection)),
            Some(Slot::Syncing { tree, .. }) => (tree, None),
            _ => return Err(DiffsError::NotReady),
        };
        let children = tree
            .children(node, with_unchanged)
            .ok_or(DiffsError::NoSuchNode)?;
        Ok(children
            .into_iter()
            .map(|child| NodeView::of(tree, selection, child))
            .collect())
    }

    /// Checks or unchecks a node of the ready diff `run`.
    pub fn toggle(
        &mut self,
        profile: ProfileId,
        run: RunId,
        node: NodeId,
    ) -> Result<Toggled, DiffsError> {
        let (tree, selection) = self.ready_mut(profile, run)?;
        if tree.node(node).is_none() {
            return Err(DiffsError::NoSuchNode);
        }
        selection.toggle(tree, node);
        Ok(toggled(tree, selection, node))
    }

    /// Chooses the version of the conflict `node` of the ready diff `run` - `winner` the side kept,
    /// `None` back to the conflict; `folder` - what [`DiffTree::folder_to_scan`] names, read before.
    pub fn resolve(
        &mut self,
        profile: ProfileId,
        run: RunId,
        node: NodeId,
        winner: Option<Side>,
        folder: Option<ScannedFolder>,
    ) -> Result<Resolved, DiffsError> {
        let (tree, selection) = self.ready_parts(profile, run)?;
        selection
            .resolve(Arc::make_mut(tree), node, winner, folder, &TimeSizeComparer)
            .map_err(DiffsError::Resolve)?;
        let tree: &DiffTree = tree;
        let view = tree
            .node(node)
            .map(|resolved| NodeView::of(tree, Some(selection), resolved))
            .ok_or(DiffsError::NoSuchNode)?;
        Ok(Resolved {
            node: view,
            above: toggled(tree, selection, node),
        })
    }

    /// The tree of the ready diff `run` - what its node ids are of.
    pub fn tree(&self, profile: ProfileId, run: RunId) -> Result<Arc<DiffTree>, DiffsError> {
        match self.slots.get(&profile) {
            Some(Slot::Ready {
                run: current, tree, ..
            }) if *current == run => Ok(tree.clone()),
            Some(Slot::Ready { .. } | Slot::Building { .. }) => Err(DiffsError::Stale),
            Some(Slot::Syncing { .. }) => Err(DiffsError::Busy),
            None => Err(DiffsError::NotReady),
        }
    }

    /// The files the included part of the ready diff `run` deletes or replaces, when they are much of a
    /// side ([`mass_deletion`]); `None` - they are not.
    pub fn mass_deletion(&self, profile: ProfileId, run: RunId) -> Result<Option<u64>, DiffsError> {
        match self.slots.get(&profile) {
            Some(Slot::Ready {
                run: current,
                tree,
                selection,
            }) if *current == run => Ok(mass_deletion(tree, selection)),
            Some(Slot::Ready { .. } | Slot::Building { .. }) => Err(DiffsError::Stale),
            Some(Slot::Syncing { .. }) => Err(DiffsError::Busy),
            None => Err(DiffsError::NotReady),
        }
    }

    /// Starts the sync of the ready diff `run`: from now on it is not built again or changed until
    /// [`Self::end_sync`].
    pub fn begin_sync(&mut self, profile: ProfileId, run: RunId) -> Result<SyncJob, DiffsError> {
        self.ready_mut(profile, run)?;
        let Some(Slot::Ready {
            run,
            tree,
            selection,
        }) = self.slots.remove(&profile)
        else {
            unreachable!("checked to be ready");
        };
        let cancel = CancelToken::new();
        self.slots.insert(
            profile,
            Slot::Syncing {
                run,
                tree: tree.clone(),
                cancel: cancel.clone(),
            },
        );
        Ok(SyncJob {
            tree,
            selection: Arc::new(selection),
            cancel,
        })
    }

    /// The sync has ended: the diff is no longer what the folders are - it is forgotten.
    pub fn end_sync(&mut self, profile: ProfileId, run: RunId) {
        if matches!(self.slots.get(&profile), Some(Slot::Syncing { run: r, .. }) if *r == run) {
            self.slots.remove(&profile);
        }
    }

    pub fn cancel_sync(&self, profile: ProfileId) {
        if let Some(Slot::Syncing { cancel, .. }) = self.slots.get(&profile) {
            cancel.cancel();
        }
    }

    /// `Busy` while any profile is synced: the presets stay as they are - none is switched, created or
    /// deleted.
    pub fn none_syncing(&self) -> Result<(), DiffsError> {
        if self
            .slots
            .values()
            .any(|slot| matches!(slot, Slot::Syncing { .. }))
        {
            return Err(DiffsError::Busy);
        }
        Ok(())
    }

    /// `Busy` while the profile is synced: its folders and the profile itself stay as they are.
    pub fn not_syncing(&self, profile: ProfileId) -> Result<(), DiffsError> {
        match self.slots.get(&profile) {
            Some(Slot::Syncing { .. }) => Err(DiffsError::Busy),
            _ => Ok(()),
        }
    }

    /// Cancels the build of the profile's diff and forgets the diff. Not while it is synced - then it
    /// is left to the sync.
    pub fn discard(&mut self, profile: ProfileId) {
        match self.slots.get(&profile) {
            Some(Slot::Syncing { .. }) | None => {}
            Some(Slot::Building { cancel, .. }) => {
                cancel.cancel();
                self.slots.remove(&profile);
            }
            Some(Slot::Ready { .. }) => {
                self.slots.remove(&profile);
            }
        }
    }

    /// [`Self::discard`] for every profile - what is not scanned has changed for all of them.
    pub fn discard_all(&mut self) {
        let profiles: Vec<ProfileId> = self.slots.keys().copied().collect();
        for profile in profiles {
            self.discard(profile);
        }
    }

    fn ready_mut(
        &mut self,
        profile: ProfileId,
        run: RunId,
    ) -> Result<(&DiffTree, &mut Selection), DiffsError> {
        let (tree, selection) = self.ready_parts(profile, run)?;
        Ok((tree, selection))
    }

    /// The tree too may change: a conflict's version chosen.
    fn ready_parts(
        &mut self,
        profile: ProfileId,
        run: RunId,
    ) -> Result<(&mut Arc<DiffTree>, &mut Selection), DiffsError> {
        match self.slots.get_mut(&profile) {
            Some(Slot::Ready {
                run: current,
                tree,
                selection,
            }) if *current == run => Ok((tree, selection)),
            Some(Slot::Ready { .. } | Slot::Building { .. }) => Err(DiffsError::Stale),
            Some(Slot::Syncing { .. }) => Err(DiffsError::Busy),
            None => Err(DiffsError::NotReady),
        }
    }

    fn is_current(&self, profile: ProfileId, run: RunId) -> bool {
        self.slots
            .get(&profile)
            .is_some_and(|slot| slot.run() == run)
    }
}

/// The checkboxes and the counts of a node and the folders above it.
fn toggled(tree: &DiffTree, selection: &Selection, node: NodeId) -> Toggled {
    let mut nodes = Vec::new();
    let mut current = Some(node);
    while let Some(id) = current {
        nodes.push(NodeCheck {
            id,
            check: selection.state(tree, id),
            included: selection.included_changes(tree, id).unwrap_or_default(),
        });
        current = tree.parent(id);
    }
    Toggled {
        nodes,
        totals: totals(tree, selection),
    }
}

fn ready_view(run: RunId, tree: &DiffTree, selection: &Selection) -> DiffReady {
    DiffReady {
        root: NodeView::of(tree, Some(selection), tree.root()),
        totals: totals(tree, selection),
        run,
        direction: tree.direction(),
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::atomic::AtomicU64;

    use resync_core::diff::{TimeSizeComparer, build};
    use resync_core::profile::SyncPair;

    use super::*;

    /// A diff of the crate's own sources to an empty folder: all added, nothing is written. The folder
    /// is removed once the diff is built - the tree is in memory.
    fn tree() -> DiffTree {
        let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let empty = tempfile::tempdir().unwrap();
        let pair = SyncPair {
            source: Some(crate_dir.join("src")),
            destination: Some(empty.path().to_path_buf()),
            ..SyncPair::default()
        };
        build(
            &pair,
            &resync_core::filter::FilterRules::default(),
            None,
            &TimeSizeComparer,
            &CancelToken::new(),
            &AtomicU64::new(0),
        )
        .unwrap()
    }

    fn ready(diffs: &mut Diffs, profile: ProfileId) -> RunId {
        let (run, _) = diffs.start(profile).unwrap();
        diffs.finish(profile, run, tree()).unwrap();
        run
    }

    fn first_child(diffs: &Diffs, profile: ProfileId) -> NodeView {
        diffs.children(profile, NodeId::ROOT, false).unwrap()[0].clone()
    }

    #[test]
    fn a_finished_build_is_ready() {
        let mut diffs = Diffs::default();
        let profile = ProfileId::new();

        let (run, _) = diffs.start(profile).unwrap();
        assert!(diffs.ready(profile).is_none());
        assert!(diffs.finish(profile, run, tree()).is_some());
        let ready = diffs.ready(profile).unwrap();
        assert_eq!(ready.run, run);
        assert_eq!(ready.root.check, Some(CheckState::Included));
    }

    #[test]
    fn the_mass_deletion_is_read_of_the_ready_diff_only() {
        let mut diffs = Diffs::default();
        let profile = ProfileId::new();
        assert!(matches!(
            diffs.mass_deletion(profile, RunId(0)),
            Err(DiffsError::NotReady)
        ));

        let run = ready(&mut diffs, profile);
        assert_eq!(diffs.mass_deletion(profile, run).unwrap(), None);
        diffs.begin_sync(profile, run).unwrap();
        assert!(matches!(
            diffs.mass_deletion(profile, run),
            Err(DiffsError::Busy)
        ));
    }

    #[test]
    fn a_new_build_cancels_the_old_and_its_result_is_stale() {
        let mut diffs = Diffs::default();
        let profile = ProfileId::new();

        let (old, old_cancel) = diffs.start(profile).unwrap();
        let (new, _) = diffs.start(profile).unwrap();

        assert!(old_cancel.is_cancelled());
        assert!(diffs.finish(profile, old, tree()).is_none());
        diffs.fail(profile, old);
        assert!(diffs.finish(profile, new, tree()).is_some());
    }

    #[test]
    fn a_discarded_diff_is_gone_and_its_build_cancelled() {
        let mut diffs = Diffs::default();
        let profile = ProfileId::new();

        let (run, cancel) = diffs.start(profile).unwrap();
        diffs.discard(profile);

        assert!(cancel.is_cancelled());
        assert!(diffs.finish(profile, run, tree()).is_none());
        assert!(diffs.ready(profile).is_none());
    }

    #[test]
    fn the_profiles_do_not_share_a_diff() {
        let mut diffs = Diffs::default();
        let (a, b) = (ProfileId::new(), ProfileId::new());

        ready(&mut diffs, a);

        assert!(diffs.ready(b).is_none());
        assert_eq!(
            diffs.children(b, NodeId::ROOT, false).unwrap_err(),
            DiffsError::NotReady
        );
    }

    #[test]
    fn a_toggle_changes_the_node_and_the_folders_above() {
        let mut diffs = Diffs::default();
        let profile = ProfileId::new();
        let run = ready(&mut diffs, profile);
        let child = first_child(&diffs, profile);

        let root_before = diffs.ready(profile).unwrap().root.included;
        let toggled = diffs.toggle(profile, run, child.node.id()).unwrap();

        assert_eq!(toggled.nodes[0].check, Some(CheckState::Excluded));
        let root = toggled.nodes.last().unwrap();
        assert_eq!(root.id, NodeId::ROOT);
        // What the child held, and the child itself, are not synced now
        assert_eq!(
            root.included.add,
            root_before.add - child.node.changes().add - 1
        );
        assert_eq!(diffs.ready(profile).unwrap().root.included, root.included);
        assert_eq!(
            first_child(&diffs, profile).check,
            Some(CheckState::Excluded)
        );
    }

    #[test]
    fn a_toggle_of_another_build_is_stale() {
        let mut diffs = Diffs::default();
        let profile = ProfileId::new();
        let old = ready(&mut diffs, profile);
        ready(&mut diffs, profile);

        let result = diffs.toggle(profile, old, NodeId::ROOT);

        assert_eq!(result.unwrap_err(), DiffsError::Stale);
    }

    #[test]
    fn a_synced_profile_is_not_built_changed_or_discarded() {
        let mut diffs = Diffs::default();
        let profile = ProfileId::new();
        let run = ready(&mut diffs, profile);

        assert!(diffs.none_syncing().is_ok());
        let job = diffs.begin_sync(profile, run).unwrap();

        assert_eq!(diffs.none_syncing().unwrap_err(), DiffsError::Busy);
        assert_eq!(diffs.start(profile).unwrap_err(), DiffsError::Busy);
        assert_eq!(
            diffs.toggle(profile, run, NodeId::ROOT).unwrap_err(),
            DiffsError::Busy
        );
        assert_eq!(diffs.begin_sync(profile, run).err(), Some(DiffsError::Busy));
        diffs.discard(profile);
        assert!(diffs.children(profile, NodeId::ROOT, false).is_ok());

        diffs.cancel_sync(profile);
        assert!(job.cancel.is_cancelled());
    }

    #[test]
    fn the_tree_is_of_the_ready_build_only() {
        let mut diffs = Diffs::default();
        let profile = ProfileId::new();
        assert_eq!(
            diffs.tree(profile, RunId(0)).unwrap_err(),
            DiffsError::NotReady
        );
        let old = ready(&mut diffs, profile);
        let run = ready(&mut diffs, profile);

        assert!(diffs.tree(profile, run).is_ok());
        assert_eq!(diffs.tree(profile, old).unwrap_err(), DiffsError::Stale);
        diffs.begin_sync(profile, run).unwrap();
        assert_eq!(diffs.tree(profile, run).unwrap_err(), DiffsError::Busy);
    }

    #[test]
    fn a_finished_sync_forgets_the_diff() {
        let mut diffs = Diffs::default();
        let profile = ProfileId::new();
        let run = ready(&mut diffs, profile);
        diffs.begin_sync(profile, run).unwrap();

        diffs.end_sync(profile, run);

        assert!(diffs.not_syncing(profile).is_ok());
        assert_eq!(
            diffs.children(profile, NodeId::ROOT, false).unwrap_err(),
            DiffsError::NotReady
        );
    }
}
