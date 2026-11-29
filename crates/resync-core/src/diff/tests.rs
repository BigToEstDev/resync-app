//! The diff on real folders: scan, match, counts, order, the errors of the roots.

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use tempfile::TempDir;

use super::*;
use crate::cancel::CancelToken;
use crate::filter::FilterRules;
use crate::profile::{NotReady, SyncDirection, SyncPair};

/// A source and a destination in one temporary folder.
pub(super) struct Fixture {
    _dir: TempDir,
    pub(super) source: PathBuf,
    pub(super) destination: PathBuf,
}

impl Fixture {
    pub(super) fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("source");
        let destination = dir.path().join("destination");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&destination).unwrap();
        Self {
            _dir: dir,
            source,
            destination,
        }
    }

    pub(super) fn pair(&self) -> SyncPair {
        SyncPair {
            source: Some(self.source.clone()),
            destination: Some(self.destination.clone()),
            direction: SyncDirection::OneWay,
            ..SyncPair::default()
        }
    }

    fn build(&self) -> Result<DiffTree, DiffError> {
        self.build_with(&self.pair(), &FilterRules::default())
    }

    /// `global` - the global filter.
    fn build_with(&self, pair: &SyncPair, global: &FilterRules) -> Result<DiffTree, DiffError> {
        build(
            pair,
            global,
            None,
            &TimeSizeComparer,
            &CancelToken::new(),
            &AtomicU64::new(0),
        )
    }
}

/// One way every action is done on the destination.
const ADD: Action = Action::Add {
    side: Side::Destination,
};
const DELETE: Action = Action::Delete {
    side: Side::Destination,
};
const UPDATE: Action = Action::Update {
    side: Side::Destination,
};

const BASE_SECS: u64 = 1_700_000_000;

/// Writes a file with `content`, modified `secs` after a fixed moment.
pub(super) fn write(root: &Path, relative: &str, content: &str, secs: u64) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, content).unwrap();
    let time = SystemTime::UNIX_EPOCH + Duration::from_secs(BASE_SECS + secs);
    File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(time)
        .unwrap();
}

/// The node at `path` (names joined by `/`), with the unchanged ones.
pub(super) fn find<'a>(tree: &'a DiffTree, path: &str) -> &'a DiffNode {
    let mut node = tree.root();
    for name in path.split('/') {
        node = tree
            .children(node.id(), true)
            .unwrap()
            .into_iter()
            .find(|child| child.name() == name)
            .unwrap_or_else(|| panic!("no {name} in {path}"));
    }
    node
}

fn names(tree: &DiffTree, id: NodeId, with_unchanged: bool) -> Vec<&str> {
    tree.children(id, with_unchanged)
        .unwrap()
        .into_iter()
        .map(DiffNode::name)
        .collect()
}

#[test]
fn each_file_gets_its_action() {
    let f = Fixture::new();
    write(&f.source, "new.txt", "a", 0);
    write(&f.destination, "old.txt", "a", 0);
    write(&f.source, "same.txt", "abc", 0);
    write(&f.destination, "same.txt", "abc", 1);
    write(&f.source, "changed.txt", "abc", 0);
    write(&f.destination, "changed.txt", "abcd", 0);

    let tree = f.build().unwrap();

    assert_eq!(find(&tree, "new.txt").action(), &ADD);
    assert_eq!(find(&tree, "old.txt").action(), &DELETE);
    assert_eq!(find(&tree, "same.txt").action(), &Action::Unchanged);
    assert_eq!(find(&tree, "changed.txt").action(), &UPDATE);
    assert_eq!(
        tree.summary(),
        ChangeCounts {
            add: 1,
            delete: 1,
            update: 1,
            conflict: 0,
            skip: 0,
            to_source: 0,
            to_destination: 3,
        }
    );
}

#[test]
fn a_folder_counts_the_changes_at_any_depth() {
    let f = Fixture::new();
    write(&f.source, "docs/a/one.txt", "1", 0);
    write(&f.source, "docs/a/two.txt", "2", 0);
    write(&f.source, "docs/same.txt", "s", 0);
    write(&f.destination, "docs/same.txt", "s", 0);
    write(&f.destination, "docs/gone.txt", "g", 0);

    let tree = f.build().unwrap();
    let docs = find(&tree, "docs");

    assert_eq!(docs.action(), &Action::Unchanged);
    // The new folder `a` and its two files; the deleted file
    assert_eq!(
        docs.changes(),
        ChangeCounts {
            add: 3,
            delete: 1,
            update: 0,
            conflict: 0,
            skip: 0,
            to_source: 0,
            to_destination: 4,
        }
    );
    assert_eq!(find(&tree, "docs/a").action(), &ADD);
    assert_eq!(find(&tree, "docs/a/one.txt").action(), &ADD);
    assert_eq!(tree.summary(), docs.changes());
}

#[test]
fn a_missing_destination_is_not_scanned_nor_created() {
    let f = Fixture::new();
    fs::remove_dir(&f.destination).unwrap();
    write(&f.source, "a/b.txt", "b", 0);

    assert!(matches!(
        f.build(),
        Err(DiffError::NotReady(NotReady::DestinationMissing))
    ));
    assert!(!f.destination.exists());
}

#[test]
fn the_unchanged_are_hidden_unless_asked() {
    let f = Fixture::new();
    write(&f.source, "same/x.txt", "x", 0);
    write(&f.destination, "same/x.txt", "x", 0);
    write(&f.source, "same.txt", "s", 0);
    write(&f.destination, "same.txt", "s", 0);
    write(&f.source, "new.txt", "n", 0);

    let tree = f.build().unwrap();

    assert_eq!(names(&tree, NodeId::ROOT, false), ["new.txt"]);
    assert_eq!(
        names(&tree, NodeId::ROOT, true),
        ["same", "new.txt", "same.txt"]
    );
}

#[test]
fn folders_come_first_then_names_in_any_case() {
    let f = Fixture::new();
    for name in ["b.txt", "A.txt", "c/x.txt", "B/x.txt"] {
        write(&f.source, name, "1", 0);
    }

    let tree = f.build().unwrap();

    assert_eq!(
        names(&tree, NodeId::ROOT, true),
        ["B", "c", "A.txt", "b.txt"]
    );
}

#[test]
fn a_file_in_place_of_a_folder_is_an_update_and_back() {
    let f = Fixture::new();
    write(&f.source, "was_folder", "now a file", 0);
    write(&f.destination, "was_folder/inner.txt", "i", 0);
    write(&f.source, "was_file/inner.txt", "i", 0);
    write(&f.destination, "was_file", "a file", 0);

    let tree = f.build().unwrap();

    let file = find(&tree, "was_folder");
    assert_eq!((file.kind(), file.action()), (NodeKind::File, &UPDATE));
    let folder = find(&tree, "was_file");
    assert_eq!(
        (folder.kind(), folder.action()),
        (NodeKind::Folder, &UPDATE)
    );
    assert_eq!(find(&tree, "was_file/inner.txt").action(), &ADD);
}

#[test]
fn the_case_of_a_name_is_no_change_where_the_file_system_ignores_it() {
    let f = Fixture::new();
    write(&f.source, "File.txt", "a", 0);
    write(&f.destination, "file.txt", "a", 0);

    let tree = f.build().unwrap();

    if crate::fs_name::CASE_INSENSITIVE {
        let node = find(&tree, "File.txt");
        assert_eq!(node.action(), &Action::Unchanged);
        assert_eq!(names(&tree, NodeId::ROOT, true).len(), 1);
    } else {
        assert_eq!(find(&tree, "File.txt").action(), &ADD);
        assert_eq!(find(&tree, "file.txt").action(), &DELETE);
    }
}

#[test]
fn a_link_is_skipped_and_not_followed() {
    let f = Fixture::new();
    write(&f.source, "target/inner.txt", "i", 0);
    let link = f.source.join("link");
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(f.source.join("target"), &link);
    // Needs the developer mode or the admin on Windows: without it there is nothing to test
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_dir(f.source.join("target"), &link);
    if made.is_err() {
        return;
    }

    let tree = f.build().unwrap();
    let node = find(&tree, "link");

    assert_eq!(node.kind(), NodeKind::Link);
    assert_eq!(node.action(), &Action::Skip(SkipReason::Link));
    assert!(tree.children(node.id(), true).unwrap().is_empty());
    assert_eq!(tree.summary().skip, 1);
}

#[cfg(unix)]
#[test]
fn an_unreadable_folder_is_skipped_and_the_scan_goes_on() {
    use std::os::unix::fs::PermissionsExt;

    let f = Fixture::new();
    write(&f.source, "locked/secret.txt", "s", 0);
    write(&f.source, "open.txt", "o", 0);
    let locked = f.source.join("locked");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
    // Root reads anything: nothing to test then
    let readable = fs::read_dir(&locked).is_ok();

    let tree = f.build();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    if readable {
        return;
    }
    let tree = tree.unwrap();

    let node = find(&tree, "locked");
    assert_eq!(node.kind(), NodeKind::Folder);
    assert!(matches!(
        node.action(),
        Action::Skip(SkipReason::Unreadable { .. })
    ));
    assert_eq!(find(&tree, "open.txt").action(), &ADD);
}

#[test]
fn nothing_is_scanned_unless_the_pair_is_ready() {
    let f = Fixture::new();
    let build_of = |pair: &SyncPair| {
        build(
            pair,
            &FilterRules::default(),
            None,
            &TimeSizeComparer,
            &CancelToken::new(),
            &AtomicU64::new(0),
        )
    };
    let mut pair = f.pair();

    pair.destination = None;
    assert!(matches!(
        build_of(&pair),
        Err(DiffError::NotReady(NotReady::NotChosen))
    ));

    pair.destination = Some(f.source.join("inner"));
    assert!(matches!(
        build_of(&pair),
        Err(DiffError::NotReady(NotReady::Invalid(_)))
    ));

    write(&f.destination, "file", "f", 0);
    pair.destination = Some(f.destination.join("file"));
    assert!(matches!(
        build_of(&pair),
        Err(DiffError::NotReady(NotReady::DestinationNotFolder))
    ));

    fs::remove_dir(&f.source).unwrap();
    assert!(matches!(
        f.build(),
        Err(DiffError::NotReady(NotReady::SourceMissing))
    ));

    fs::write(&f.source, "a file").unwrap();
    assert!(matches!(
        f.build(),
        Err(DiffError::NotReady(NotReady::SourceNotFolder))
    ));
}

#[test]
fn a_cancelled_build_stops() {
    let f = Fixture::new();
    write(&f.source, "a.txt", "a", 0);
    let cancel = CancelToken::new();
    cancel.cancel();

    let result = build(
        &f.pair(),
        &FilterRules::default(),
        None,
        &TimeSizeComparer,
        &cancel,
        &AtomicU64::new(0),
    );

    assert!(matches!(result, Err(DiffError::Cancelled)));
}

#[test]
fn the_progress_counts_both_sides() {
    let f = Fixture::new();
    write(&f.source, "a/b.txt", "b", 0);
    write(&f.destination, "c.txt", "c", 0);
    let scanned = AtomicU64::new(0);

    build(
        &f.pair(),
        &FilterRules::default(),
        None,
        &TimeSizeComparer,
        &CancelToken::new(),
        &scanned,
    )
    .unwrap();

    assert_eq!(scanned.load(Ordering::Relaxed), 3);
}

#[test]
fn a_node_knows_its_path() {
    let f = Fixture::new();
    write(&f.source, "a/b/c.txt", "c", 0);

    let tree = f.build().unwrap();

    assert_eq!(tree.relative_path(NodeId::ROOT).unwrap(), PathBuf::new());
    let node = find(&tree, "a/b/c.txt");
    assert_eq!(
        tree.relative_path(node.id()).unwrap(),
        Path::new("a").join("b").join("c.txt")
    );
}

#[test]
fn a_node_is_serialized_as_the_ui_reads_it() {
    let f = Fixture::new();
    write(&f.source, "a.txt", "abc", 0);
    write(&f.source, "dir/x.txt", "x", 0);

    let tree = f.build().unwrap();
    let file = serde_json::to_value(find(&tree, "a.txt")).unwrap();
    let dir = serde_json::to_value(find(&tree, "dir")).unwrap();
    let skip = serde_json::to_value(Action::Skip(SkipReason::Unreadable {
        message: "denied".into(),
    }))
    .unwrap();

    assert_eq!(file["name"], "a.txt");
    assert_eq!(file["kind"], "file");
    assert_eq!(
        file["action"],
        serde_json::json!({ "type": "add", "side": "destination" })
    );
    assert_eq!(file["source"]["size"], 3);
    assert_eq!(file["source"]["modifiedMs"], BASE_SECS * 1000);
    assert_eq!(file["destination"], serde_json::Value::Null);
    assert_eq!(file["hasChildren"], false);
    assert_eq!(dir["hasChildren"], true);
    assert_eq!(dir["changes"]["add"], 1);
    assert_eq!(
        skip,
        serde_json::json!({ "type": "skip", "reason": "unreadable", "message": "denied" })
    );
}

#[test]
fn a_folder_of_a_filter_is_shown_but_not_looked_into() {
    let f = Fixture::new();
    write(&f.source, "own/a.txt", "a", 0);
    write(&f.destination, "own/b.txt", "b", 0);
    write(&f.source, "docs/cache/c.txt", "c", 0);
    write(&f.destination, "global/d.txt", "d", 0);
    write(&f.source, "docs/e.txt", "e", 0);
    let pair = SyncPair {
        filter: crate::filter::FilterRules {
            folders: vec![PathBuf::from("own")],
            ..Default::default()
        },
        ..f.pair()
    };
    let global = FilterRules {
        folders: vec![
            f.source.join("docs").join("cache"),
            f.destination.join("global"),
        ],
        ..FilterRules::default()
    };

    let tree = f.build_with(&pair, &global).unwrap();

    // Shown with the unchanged ones
    assert_eq!(names(&tree, NodeId::ROOT, false), ["docs"]);

    for path in ["own", "docs/cache", "global"] {
        let node = find(&tree, path);
        assert_eq!(node.action(), &Action::Skip(SkipReason::Filtered), "{path}");
        assert!(names(&tree, node.id(), true).is_empty(), "{path}");
    }
    assert_eq!(find(&tree, "docs/e.txt").action(), &ADD);
    // Not a problem to look at: only the new file and its folder are counted
    assert_eq!(tree.root().changes().add, 2);
    assert_eq!(tree.root().changes().skip, 0);
}

#[test]
fn a_file_of_a_filter_is_shown_left_out_on_either_side() {
    let f = Fixture::new();
    write(&f.source, "own.txt", "a", 0);
    write(&f.destination, "docs/secret.txt", "b", 0);
    write(&f.source, "docs/a.TMP", "c", 0);
    write(&f.destination, "b.tmp", "d", 0);
    write(&f.source, "docs/e.txt", "e", 0);
    let pair = SyncPair {
        filter: FilterRules {
            files: vec![PathBuf::from("own.txt")],
            masks: vec!["*.tmp".into()],
            ..FilterRules::default()
        },
        ..f.pair()
    };
    let global = FilterRules {
        files: vec![f.destination.join("docs").join("secret.txt")],
        ..FilterRules::default()
    };

    let tree = f.build_with(&pair, &global).unwrap();

    for path in ["own.txt", "docs/secret.txt", "docs/a.TMP", "b.tmp"] {
        let node = find(&tree, path);
        assert_eq!(node.action(), &Action::Skip(SkipReason::Filtered), "{path}");
        assert_eq!(node.kind(), NodeKind::File, "{path}");
    }
    assert_eq!(find(&tree, "docs/e.txt").action(), &ADD);
    assert_eq!(tree.root().changes().add, 1);
    assert_eq!(tree.root().changes().skip, 0);
}

#[test]
fn a_side_in_the_global_filter_is_not_scanned() {
    let f = Fixture::new();
    assert!(matches!(
        f.build_with(
            &f.pair(),
            &FilterRules {
                folders: vec![f.source.clone()],
                ..FilterRules::default()
            }
        ),
        Err(DiffError::NotReady(NotReady::SourceFiltered))
    ));
}
