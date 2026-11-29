//! The two-way sync on real folders: each action on its side, the versions under the side, the baseline
//! it leaves - after which the next diff has nothing to do.

use std::fs;
use std::sync::atomic::AtomicU64;

use time::macros::datetime;

use super::tests::{Deleter, Fixture, find, id, listing, read, write};
use super::*;
use crate::baseline::{BaseEntry, Baseline};
use crate::cancel::CancelToken;
use crate::diff::{
    Action, ConflictKind, DiffTree, NodeId, NodeKind, ResolveError, Side, TimeSizeComparer, build,
};
use crate::filter::FilterRules;
use crate::profile::{SyncDirection, SyncPair};

impl Fixture {
    fn two_way(&self, filter: FilterRules) -> SyncPair {
        SyncPair {
            source: Some(self.source.clone()),
            destination: Some(self.destination.clone()),
            direction: SyncDirection::TwoWay,
            filter,
            ..SyncPair::default()
        }
    }

    fn diff(&self, baseline: Option<&Baseline>) -> DiffTree {
        self.diff_filtered(baseline, FilterRules::default())
    }

    fn diff_filtered(&self, baseline: Option<&Baseline>, filter: FilterRules) -> DiffTree {
        build(
            &self.two_way(filter),
            &FilterRules::default(),
            baseline,
            &TimeSizeComparer,
            &CancelToken::new(),
            &AtomicU64::new(0),
        )
        .unwrap()
    }

    /// Syncs `selection` of `tree` with `disposer`; the baseline it leaves after `old`.
    fn run(
        &self,
        tree: &DiffTree,
        selection: &Selection,
        disposer: &dyn Disposer,
        old: Option<&Baseline>,
    ) -> (SyncReport, Baseline) {
        let synced = sync_with(
            tree,
            selection,
            disposer,
            &CancelToken::new(),
            &SyncProgress::default(),
        )
        .unwrap();
        let baseline = Baseline::after(tree, old, |id| synced.done.contains(id));
        (synced.report, baseline)
    }

    /// The diff with `old` synced whole - and the baseline after it.
    fn sync_all(&self, old: Option<&Baseline>) -> Baseline {
        let tree = self.diff(old);
        let (report, baseline) = self.run(&tree, &Selection::new(&tree), &Deleter::default(), old);
        assert!(report.failures.is_empty(), "{:?}", report.failures);
        baseline
    }
}

fn assert_nothing_to_do(tree: &DiffTree) {
    let summary = tree.summary();
    assert_eq!((summary.changed(), summary.conflict), (0, 0), "{summary:?}");
}

#[test]
fn the_first_sync_makes_both_sides_alike() {
    let f = Fixture::new();
    write(&f.source, "left.txt", "l", 0);
    write(&f.destination, "right.txt", "r", 0);
    write(&f.destination, "docs/inner.txt", "i", 0);

    let baseline = f.sync_all(None);

    let all = vec!["docs", "docs/inner.txt", "left.txt", "right.txt"];
    assert_eq!(listing(&f.source), all);
    assert_eq!(listing(&f.destination), all);
    assert_nothing_to_do(&f.diff(Some(&baseline)));
}

#[test]
fn changes_and_deletions_of_both_sides_go_to_the_other() {
    let f = Fixture::new();
    for (path, content) in [
        ("a.txt", "a"),
        ("b.txt", "b"),
        ("c.txt", "c"),
        ("d.txt", "d"),
    ] {
        write(&f.source, path, content, 0);
        write(&f.destination, path, content, 0);
    }
    let baseline = f.sync_all(None);
    write(&f.source, "a.txt", "a left", 10);
    write(&f.destination, "b.txt", "b right", 10);
    fs::remove_file(f.source.join("c.txt")).unwrap();
    fs::remove_file(f.destination.join("d.txt")).unwrap();

    let baseline = f.sync_all(Some(&baseline));

    assert_eq!(read(&f.destination.join("a.txt")), "a left");
    assert_eq!(read(&f.source.join("b.txt")), "b right");
    assert_eq!(listing(&f.source), vec!["a.txt", "b.txt"]);
    assert_eq!(listing(&f.destination), vec!["a.txt", "b.txt"]);
    assert_nothing_to_do(&f.diff(Some(&baseline)));
}

#[test]
fn a_folder_deleted_on_one_side_comes_back_with_what_changed_in_it() {
    let f = Fixture::new();
    write(&f.source, "docs/old.txt", "o", 0);
    write(&f.source, "docs/kept.txt", "k", 0);
    let baseline = f.sync_all(None);
    fs::remove_dir_all(f.source.join("docs")).unwrap();
    write(&f.destination, "docs/kept.txt", "k changed", 10);

    let baseline = f.sync_all(Some(&baseline));

    assert_eq!(listing(&f.source), vec!["docs", "docs/kept.txt"]);
    assert_eq!(listing(&f.destination), vec!["docs", "docs/kept.txt"]);
    assert_eq!(read(&f.source.join("docs/kept.txt")), "k changed");
    assert_nothing_to_do(&f.diff(Some(&baseline)));
}

#[test]
fn the_replaced_and_the_deleted_go_to_the_versions_under_their_side() {
    let f = Fixture::new();
    write(&f.source, "a.txt", "a", 0);
    write(&f.source, "b.txt", "b", 0);
    let baseline = f.sync_all(None);
    write(&f.destination, "a.txt", "a right", 10);
    fs::remove_file(f.destination.join("b.txt")).unwrap();
    let versions = tempfile::tempdir().unwrap();
    let disposer = VersionsDisposer::new(
        versions.path().to_path_buf(),
        VersionNaming::TimestampFolder,
        datetime!(2026-11-29 10:15:00 UTC),
    );

    let tree = f.diff(Some(&baseline));
    let (report, _) = f.run(&tree, &Selection::new(&tree), &disposer, Some(&baseline));

    assert!(report.failures.is_empty(), "{:?}", report.failures);
    let run = versions.path().join("2026-11-29_101500");
    assert_eq!(read(&run.join(SOURCE_SIDE).join("a.txt")), "a");
    assert_eq!(read(&run.join(SOURCE_SIDE).join("b.txt")), "b");
    assert_eq!(read(&f.source.join("a.txt")), "a right");
    assert!(!f.source.join("b.txt").exists());
}

#[test]
fn what_is_not_synced_is_found_again_by_the_next_diff() {
    let f = Fixture::new();
    write(&f.source, "left.txt", "l", 0);
    write(&f.source, "both.txt", "one", 0);
    write(&f.destination, "both.txt", "other", 0);
    write(&f.source, "kept.txt", "k", 0);
    write(&f.destination, "kept.txt", "k", 0);
    let tree = f.diff(None);
    let mut selection = Selection::new(&tree);
    assert!(selection.toggle(&tree, id(&tree, "left.txt")));

    let (report, baseline) = f.run(&tree, &selection, &Deleter::default(), None);

    assert_eq!(report.done, 0);
    assert!(!f.destination.join("left.txt").exists());
    // Neither the excluded nor the conflict is in the baseline: as at the first sync again
    let next = f.diff(Some(&baseline));
    assert_eq!(
        find(&next, "left.txt").action(),
        &Action::Add {
            side: Side::Destination
        }
    );
    assert_eq!(
        find(&next, "both.txt").action(),
        &Action::Conflict {
            kind: ConflictKind::BothNew
        }
    );
    assert!(baseline.root.get("kept.txt".as_ref()).is_some());
}

#[test]
fn a_file_of_the_filter_keeps_its_baseline() {
    let f = Fixture::new();
    write(&f.source, "cache.tmp", "c", 0);
    write(&f.source, "a.txt", "a", 0);
    let baseline = f.sync_all(None);
    let filter = FilterRules {
        masks: vec!["*.tmp".into()],
        ..FilterRules::default()
    };
    fs::remove_file(f.source.join("cache.tmp")).unwrap();

    let tree = f.diff_filtered(Some(&baseline), filter);
    let (_, after) = f.run(
        &tree,
        &Selection::new(&tree),
        &Deleter::default(),
        Some(&baseline),
    );

    assert!(matches!(
        after.root.get("cache.tmp".as_ref()),
        Some(BaseEntry::File(_))
    ));
    // Out of the filter again: deleted on one side since the last sync, not new on the other
    assert_eq!(
        find(&f.diff(Some(&after)), "cache.tmp").action(),
        &Action::Delete {
            side: Side::Destination
        }
    );
}

#[test]
fn a_cancelled_sync_leaves_the_baseline_as_it_was() {
    let f = Fixture::new();
    write(&f.source, "a.txt", "a", 0);
    let tree = f.diff(None);
    let cancel = CancelToken::new();
    cancel.cancel();

    let synced = sync_with(
        &tree,
        &Selection::new(&tree),
        &Deleter::default(),
        &cancel,
        &SyncProgress::default(),
    )
    .unwrap();
    let baseline = Baseline::after(&tree, None, |id| synced.done.contains(id));

    assert!(synced.report.cancelled);
    assert!(baseline.root.is_empty());
}

// --- the counts by side, the choice of a conflict ---

fn resolve(tree: &mut DiffTree, selection: &mut Selection, path: &str, winner: Option<Side>) {
    let node = id(tree, path);
    let folder = winner
        .filter(|side| tree.folder_to_scan(node, *side).is_some())
        .map(|side| {
            tree.scan_folder(
                node,
                side,
                &FilterRules::default(),
                &FilterRules::default(),
                &CancelToken::new(),
            )
            .unwrap()
        });
    selection
        .resolve(tree, node, winner, folder, &TimeSizeComparer)
        .unwrap();
}

/// Syncs the included part of `tree` and diffs again with the baseline it leaves.
fn sync_and_diff(f: &Fixture, tree: &DiffTree, selection: &Selection) -> DiffTree {
    let (report, baseline) = f.run(tree, selection, &Deleter::default(), None);
    assert!(report.failures.is_empty(), "{:?}", report.failures);
    f.diff(Some(&baseline))
}

#[test]
fn the_changes_are_counted_by_the_side_they_are_done_on() {
    let f = Fixture::new();
    write(&f.source, "docs/a.txt", "a", 0);
    write(&f.destination, "b.txt", "b", 0);

    let summary = f.diff(None).summary();

    assert_eq!((summary.to_destination, summary.to_source), (2, 1));
    assert_eq!(
        summary.to_destination + summary.to_source,
        summary.changed()
    );
}

#[test]
fn a_conflict_takes_the_version_chosen() {
    let f = Fixture::new();
    write(&f.source, "both.txt", "one", 0);
    write(&f.destination, "both.txt", "the other", 0);
    let mut tree = f.diff(None);
    let mut selection = Selection::new(&tree);

    resolve(
        &mut tree,
        &mut selection,
        "both.txt",
        Some(Side::Destination),
    );

    let node = find(&tree, "both.txt");
    assert_eq!(node.action(), &Action::Update { side: Side::Source });
    assert_eq!(node.conflict(), Some(ConflictKind::BothNew));
    let summary = tree.summary();
    assert_eq!(
        (summary.conflict, summary.update, summary.to_source),
        (0, 1, 1)
    );
    assert_eq!(
        selection.state(&tree, node.id()),
        Some(CheckState::Included)
    );

    let next = sync_and_diff(&f, &tree, &selection);
    assert_eq!(read(&f.source.join("both.txt")), "the other");
    assert_nothing_to_do(&next);
}

#[test]
fn a_choice_goes_back_to_the_conflict_and_to_another_side() {
    let f = Fixture::new();
    write(&f.source, "both.txt", "one", 0);
    write(&f.destination, "both.txt", "the other", 0);
    write(&f.source, "left.txt", "l", 0);
    let mut tree = f.diff(None);
    let built = tree.summary();
    let mut selection = Selection::new(&tree);

    resolve(&mut tree, &mut selection, "both.txt", Some(Side::Source));
    assert!(selection.toggle(&tree, id(&tree, "both.txt")));
    resolve(&mut tree, &mut selection, "both.txt", None);

    assert_eq!(tree.summary(), built);
    assert_eq!(selection.state(&tree, id(&tree, "both.txt")), None);
    assert_eq!(selection.included_changes(&tree, NodeId::ROOT), Some(built));

    // Excluded before: included with the new choice
    resolve(
        &mut tree,
        &mut selection,
        "both.txt",
        Some(Side::Destination),
    );
    assert_eq!(
        selection.state(&tree, id(&tree, "both.txt")),
        Some(CheckState::Included)
    );
}

#[test]
fn a_folder_chosen_over_a_file_is_read_and_added_with_its_content() {
    let f = Fixture::new();
    write(&f.source, "kind", "a file", 0);
    write(&f.destination, "kind/inner.txt", "i", 0);
    let mut tree = f.diff(None);
    let mut selection = Selection::new(&tree);
    let node = id(&tree, "kind");
    assert_eq!(
        selection.resolve(
            &mut tree,
            node,
            Some(Side::Destination),
            None,
            &TimeSizeComparer
        ),
        Err(ResolveError::FolderNotScanned)
    );

    resolve(&mut tree, &mut selection, "kind", Some(Side::Destination));

    assert_eq!(
        find(&tree, "kind").action(),
        &Action::Update { side: Side::Source }
    );
    assert_eq!(
        find(&tree, "kind/inner.txt").action(),
        &Action::Add { side: Side::Source }
    );
    assert_eq!(tree.summary().to_source, 2);
    let next = sync_and_diff(&f, &tree, &selection);
    assert_eq!(read(&f.source.join("kind/inner.txt")), "i");
    assert_nothing_to_do(&next);
}

#[test]
fn a_file_chosen_over_a_folder_replaces_it() {
    let f = Fixture::new();
    write(&f.source, "kind", "a file", 0);
    write(&f.destination, "kind/inner.txt", "i", 0);
    let mut tree = f.diff(None);
    let mut selection = Selection::new(&tree);

    // The folder first, then the file: what the folder put below is not synced
    resolve(&mut tree, &mut selection, "kind", Some(Side::Destination));
    resolve(&mut tree, &mut selection, "kind", Some(Side::Source));

    let node = find(&tree, "kind");
    assert_eq!(node.kind(), NodeKind::File);
    assert_eq!(
        node.action(),
        &Action::Update {
            side: Side::Destination
        }
    );
    assert_eq!(tree.summary().changed(), 1);
    let next = sync_and_diff(&f, &tree, &selection);
    assert_eq!(read(&f.destination.join("kind")), "a file");
    assert_nothing_to_do(&next);
}

#[test]
fn only_a_conflict_is_chosen() {
    let f = Fixture::new();
    write(&f.source, "left.txt", "l", 0);
    let mut tree = f.diff(None);
    let mut selection = Selection::new(&tree);
    let node = id(&tree, "left.txt");

    assert_eq!(
        selection.resolve(&mut tree, node, Some(Side::Source), None, &TimeSizeComparer),
        Err(ResolveError::NotConflict)
    );
}
