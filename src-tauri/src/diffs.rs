//! The diffs of the profiles, in memory only: one per profile, being built or ready.

use std::collections::HashMap;
use std::sync::Arc;

use resync_core::cancel::CancelToken;
use resync_core::diff::DiffTree;
use resync_core::profile::ProfileId;
use serde::Serialize;

/// A build of a diff; a newer build of the profile makes an older one stale, so a late result of a
/// cancelled build never replaces the diff of the next one. The UI keys what it remembers of a diff (the
/// open folders) by it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct RunId(u64);

enum Slot {
    Building { run: RunId, cancel: CancelToken },
    Ready { run: RunId, tree: Arc<DiffTree> },
}

impl Slot {
    fn run(&self) -> RunId {
        match self {
            Self::Building { run, .. } | Self::Ready { run, .. } => *run,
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
    pub fn start(&mut self, profile: ProfileId) -> (RunId, CancelToken) {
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
        (run, cancel)
    }

    /// Keeps the tree of a build if it is still the profile's current one; `false` - it is stale.
    pub fn finish(&mut self, profile: ProfileId, run: RunId, tree: DiffTree) -> bool {
        if !self.is_current(profile, run) {
            return false;
        }
        self.slots.insert(
            profile,
            Slot::Ready {
                run,
                tree: Arc::new(tree),
            },
        );
        true
    }

    /// Forgets a build that failed, if it is still the current one.
    pub fn fail(&mut self, profile: ProfileId, run: RunId) {
        if self.is_current(profile, run) {
            self.slots.remove(&profile);
        }
    }

    /// The ready diff of the profile and its build; `None` while it is built or when there is none.
    pub fn ready(&self, profile: ProfileId) -> Option<(RunId, Arc<DiffTree>)> {
        match self.slots.get(&profile)? {
            Slot::Ready { run, tree } => Some((*run, tree.clone())),
            Slot::Building { .. } => None,
        }
    }

    pub fn tree(&self, profile: ProfileId) -> Option<Arc<DiffTree>> {
        self.ready(profile).map(|(_, tree)| tree)
    }

    /// Cancels the build of the profile's diff and forgets the diff.
    pub fn discard(&mut self, profile: ProfileId) {
        if let Some(Slot::Building { cancel, .. }) = self.slots.remove(&profile) {
            cancel.cancel();
        }
    }

    fn is_current(&self, profile: ProfileId, run: RunId) -> bool {
        self.slots
            .get(&profile)
            .is_some_and(|slot| slot.run() == run)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::atomic::AtomicU64;

    use resync_core::diff::{TimeSizeComparer, build};
    use resync_core::profile::SyncPair;

    use super::*;

    /// A diff of the crate's own sources to a folder that does not exist: read only, no temporary files.
    fn tree() -> DiffTree {
        let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let pair = SyncPair {
            source: Some(crate_dir.join("src")),
            destination: Some(crate_dir.join("no-such-folder")),
            ..SyncPair::default()
        };
        build(
            &pair,
            &TimeSizeComparer,
            &CancelToken::new(),
            &AtomicU64::new(0),
        )
        .unwrap()
    }

    #[test]
    fn a_finished_build_is_ready() {
        let mut diffs = Diffs::default();
        let profile = ProfileId::new();

        let (run, _) = diffs.start(profile);
        assert!(diffs.tree(profile).is_none());
        assert!(diffs.finish(profile, run, tree()));
        assert!(diffs.tree(profile).is_some());
        assert_eq!(diffs.ready(profile).map(|(ready, _)| ready), Some(run));
    }

    #[test]
    fn a_new_build_cancels_the_old_and_its_result_is_stale() {
        let mut diffs = Diffs::default();
        let profile = ProfileId::new();

        let (old, old_cancel) = diffs.start(profile);
        let (new, _) = diffs.start(profile);

        assert!(old_cancel.is_cancelled());
        assert!(!diffs.finish(profile, old, tree()));
        diffs.fail(profile, old);
        assert!(diffs.finish(profile, new, tree()));
    }

    #[test]
    fn a_discarded_diff_is_gone_and_its_build_cancelled() {
        let mut diffs = Diffs::default();
        let profile = ProfileId::new();

        let (run, cancel) = diffs.start(profile);
        diffs.discard(profile);

        assert!(cancel.is_cancelled());
        assert!(!diffs.finish(profile, run, tree()));
        assert!(diffs.tree(profile).is_none());
    }

    #[test]
    fn the_profiles_do_not_share_a_diff() {
        let mut diffs = Diffs::default();
        let (a, b) = (ProfileId::new(), ProfileId::new());

        let (run, _) = diffs.start(a);
        diffs.finish(a, run, tree());

        assert!(diffs.tree(b).is_none());
    }
}
