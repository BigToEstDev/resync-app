//! The two-way diff on real folders: each side against the baseline of the last sync.

use std::fs;
use std::sync::atomic::AtomicU64;

use super::tests::{Fixture, find, write};
use super::*;
use crate::baseline::Baseline;
use crate::cancel::CancelToken;
use crate::filter::FilterRules;
use crate::profile::{SyncDirection, SyncPair};

const TO_SOURCE: Side = Side::Source;
const TO_DESTINATION: Side = Side::Destination;

impl Fixture {
    fn two_way(&self) -> SyncPair {
        SyncPair {
            direction: SyncDirection::TwoWay,
            ..self.pair()
        }
    }

    fn build_two_way(&self, baseline: Option<&Baseline>) -> DiffTree {
        self.build_pair(&self.two_way(), baseline)
    }

    fn build_pair(&self, pair: &SyncPair, baseline: Option<&Baseline>) -> DiffTree {
        build(
            pair,
            &FilterRules::default(),
            baseline,
            &TimeSizeComparer,
            &CancelToken::new(),
            &AtomicU64::new(0),
        )
        .unwrap()
    }

    /// The files on both sides alike - `(path, content)` - and the baseline of them, as a sync leaves it.
    fn synced(&self, files: &[(&str, &str)]) -> Baseline {
        for (path, content) in files {
            write(&self.source, path, content, 0);
            write(&self.destination, path, content, 0);
        }
        let tree = self.build_two_way(None);
        assert!(tree.summary().is_empty(), "{:?}", tree.summary());
        Baseline::of_tree(&tree)
    }
}

fn action(tree: &DiffTree, path: &str) -> Action {
    find(tree, path).action().clone()
}

fn add(side: Side) -> Action {
    Action::Add { side }
}

fn delete(side: Side) -> Action {
    Action::Delete { side }
}

fn update(side: Side) -> Action {
    Action::Update { side }
}

fn conflict(kind: ConflictKind) -> Action {
    Action::Conflict { kind }
}

#[test]
fn the_first_sync_copies_what_is_on_one_side_and_deletes_nothing() {
    let f = Fixture::new();
    write(&f.source, "left.txt", "l", 0);
    write(&f.destination, "right.txt", "r", 0);
    write(&f.source, "docs/a.txt", "a", 0);
    write(&f.source, "same.txt", "s", 0);
    write(&f.destination, "same.txt", "s", 0);
    write(&f.source, "both.txt", "one", 0);
    write(&f.destination, "both.txt", "other", 0);

    let tree = f.build_two_way(None);

    assert_eq!(action(&tree, "left.txt"), add(TO_DESTINATION));
    assert_eq!(action(&tree, "right.txt"), add(TO_SOURCE));
    assert_eq!(action(&tree, "docs"), add(TO_DESTINATION));
    assert_eq!(action(&tree, "docs/a.txt"), add(TO_DESTINATION));
    assert_eq!(action(&tree, "same.txt"), Action::Unchanged);
    assert_eq!(action(&tree, "both.txt"), conflict(ConflictKind::BothNew));
    let summary = tree.summary();
    assert_eq!((summary.add, summary.delete, summary.conflict), (4, 0, 1));
}

#[test]
fn a_file_changed_on_one_side_replaces_the_other() {
    let f = Fixture::new();
    let baseline = f.synced(&[("a.txt", "a"), ("b.txt", "b")]);
    write(&f.source, "a.txt", "a changed", 10);
    write(&f.destination, "b.txt", "b changed", 10);

    let tree = f.build_two_way(Some(&baseline));

    assert_eq!(action(&tree, "a.txt"), update(TO_DESTINATION));
    assert_eq!(action(&tree, "b.txt"), update(TO_SOURCE));
}

#[test]
fn changed_on_both_sides_is_a_conflict_unless_alike() {
    let f = Fixture::new();
    let baseline = f.synced(&[("a.txt", "a"), ("b.txt", "b")]);
    write(&f.source, "a.txt", "left", 10);
    write(&f.destination, "a.txt", "right!", 20);
    write(&f.source, "b.txt", "b again", 30);
    write(&f.destination, "b.txt", "b again", 30);

    let tree = f.build_two_way(Some(&baseline));

    assert_eq!(action(&tree, "a.txt"), conflict(ConflictKind::BothChanged));
    assert_eq!(action(&tree, "b.txt"), Action::Unchanged);
    let summary = tree.summary();
    assert_eq!(summary.conflict, 1);
    // A conflict is not synced until a side is chosen
    assert_eq!(summary.changed(), 0);
    assert!(!find(&tree, "a.txt").is_changed());
    assert!(find(&tree, "a.txt").has_changes());
}

#[test]
fn deleted_on_one_side_is_deleted_on_the_other() {
    let f = Fixture::new();
    let baseline = f.synced(&[("a.txt", "a"), ("b.txt", "b"), ("docs/c.txt", "c")]);
    fs::remove_file(f.source.join("a.txt")).unwrap();
    fs::remove_file(f.destination.join("b.txt")).unwrap();
    fs::remove_dir_all(f.source.join("docs")).unwrap();

    let tree = f.build_two_way(Some(&baseline));

    assert_eq!(action(&tree, "a.txt"), delete(TO_DESTINATION));
    assert_eq!(action(&tree, "b.txt"), delete(TO_SOURCE));
    assert_eq!(action(&tree, "docs"), delete(TO_DESTINATION));
    assert_eq!(action(&tree, "docs/c.txt"), delete(TO_DESTINATION));
}

#[test]
fn changed_on_one_side_and_deleted_on_the_other_is_kept() {
    let f = Fixture::new();
    let baseline = f.synced(&[("a.txt", "a"), ("b.txt", "b")]);
    fs::remove_file(f.source.join("a.txt")).unwrap();
    write(&f.destination, "a.txt", "a changed", 10);
    fs::remove_file(f.destination.join("b.txt")).unwrap();
    write(&f.source, "b.txt", "b changed", 10);

    let tree = f.build_two_way(Some(&baseline));

    assert_eq!(action(&tree, "a.txt"), add(TO_SOURCE));
    assert_eq!(action(&tree, "b.txt"), add(TO_DESTINATION));
    assert_eq!(tree.summary().delete, 0);
}

#[test]
fn a_folder_deleted_on_one_side_is_added_back_for_what_changed_in_it_on_the_other() {
    let f = Fixture::new();
    let baseline = f.synced(&[("docs/old.txt", "o"), ("docs/kept.txt", "k")]);
    fs::remove_dir_all(f.source.join("docs")).unwrap();
    write(&f.destination, "docs/kept.txt", "k changed", 10);
    write(&f.destination, "docs/new.txt", "n", 10);

    let tree = f.build_two_way(Some(&baseline));

    assert_eq!(action(&tree, "docs"), add(TO_SOURCE));
    assert_eq!(action(&tree, "docs/kept.txt"), add(TO_SOURCE));
    assert_eq!(action(&tree, "docs/new.txt"), add(TO_SOURCE));
    // Unchanged where it is: the deletion on the other side holds for it
    assert_eq!(action(&tree, "docs/old.txt"), delete(TO_DESTINATION));
}

#[test]
fn created_on_one_side_since_the_last_sync_is_copied() {
    let f = Fixture::new();
    let baseline = f.synced(&[("a.txt", "a")]);
    write(&f.source, "new/left.txt", "l", 10);
    write(&f.destination, "right.txt", "r", 10);

    let tree = f.build_two_way(Some(&baseline));

    assert_eq!(action(&tree, "new"), add(TO_DESTINATION));
    assert_eq!(action(&tree, "new/left.txt"), add(TO_DESTINATION));
    assert_eq!(action(&tree, "right.txt"), add(TO_SOURCE));
    assert_eq!(action(&tree, "a.txt"), Action::Unchanged);
}

#[test]
fn a_file_turned_into_a_folder_on_one_side_replaces_it_on_the_other() {
    let f = Fixture::new();
    let baseline = f.synced(&[("kind", "a file")]);
    fs::remove_file(f.source.join("kind")).unwrap();
    write(&f.source, "kind/inner.txt", "i", 10);

    let tree = f.build_two_way(Some(&baseline));

    let node = find(&tree, "kind");
    assert_eq!(node.action(), &update(TO_DESTINATION));
    assert_eq!(node.kind(), NodeKind::Folder);
    assert!(node.kinds_differ());
    assert_eq!(action(&tree, "kind/inner.txt"), add(TO_DESTINATION));
}

#[test]
fn a_file_and_a_folder_of_one_name_without_a_baseline_are_a_conflict() {
    let f = Fixture::new();
    write(&f.source, "kind", "a file", 0);
    write(&f.destination, "kind/inner.txt", "i", 0);

    let tree = f.build_two_way(None);

    let node = find(&tree, "kind");
    assert_eq!(node.action(), &conflict(ConflictKind::BothNew));
    assert_eq!(node.kind(), NodeKind::Folder);
    assert!(node.kinds_differ());
    // Its content is not synced until a side is chosen
    assert!(tree.children(node.id(), true).unwrap().is_empty());
    assert_eq!(tree.summary().changed(), 0);
}

#[test]
fn a_baseline_of_other_folders_is_not_used() {
    let f = Fixture::new();
    let baseline = f.synced(&[("a.txt", "a")]);
    let other = Baseline {
        destination: f.destination.join("elsewhere"),
        ..baseline
    };
    fs::remove_file(f.source.join("a.txt")).unwrap();

    let tree = f.build_two_way(Some(&other));

    // As at the first sync: copied back, not deleted
    assert_eq!(action(&tree, "a.txt"), add(TO_SOURCE));
}

#[test]
fn one_way_the_baseline_is_not_looked_at() {
    let f = Fixture::new();
    let baseline = f.synced(&[("a.txt", "a")]);
    fs::remove_file(f.source.join("a.txt")).unwrap();

    let tree = f.build_pair(&f.pair(), Some(&baseline));

    assert_eq!(action(&tree, "a.txt"), delete(TO_DESTINATION));
}

#[test]
fn the_baseline_holds_what_is_alike_on_both_sides() {
    let f = Fixture::new();
    write(&f.source, "docs/a.txt", "a", 0);
    write(&f.destination, "docs/a.txt", "a", 0);
    write(&f.source, "only.txt", "o", 0);
    write(&f.source, "both.txt", "one", 0);
    write(&f.destination, "both.txt", "other", 0);

    let baseline = Baseline::of_tree(&f.build_two_way(None));

    let Some(crate::baseline::BaseEntry::Folder(docs)) = baseline.root.get("docs".as_ref()) else {
        panic!("no docs in {baseline:?}");
    };
    assert!(docs.get("a.txt".as_ref()).is_some());
    assert!(baseline.root.get("only.txt".as_ref()).is_none());
    assert!(baseline.root.get("both.txt".as_ref()).is_none());
    assert_eq!(baseline.source, f.source);
}

#[test]
fn a_conflict_is_serialized_with_its_kind() {
    let value = serde_json::to_value(conflict(ConflictKind::BothChanged)).unwrap();
    assert_eq!(
        value,
        serde_json::json!({ "type": "conflict", "kind": "bothChanged" })
    );
    let value = serde_json::to_value(delete(TO_SOURCE)).unwrap();
    assert_eq!(
        value,
        serde_json::json!({ "type": "delete", "side": "source" })
    );
}
