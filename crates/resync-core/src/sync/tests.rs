//! The sync on real folders: exclusions, the order, the checks against the disk, copying, removing.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::AtomicU64;
use std::time::{Duration, SystemTime};

use tempfile::TempDir;

use super::copy::{CopyError, copy_file};
use super::*;
use crate::cancel::CancelToken;
use crate::diff::{DiffNode, DiffTree, NodeId, Side, TimeSizeComparer, build};
use crate::filter::FilterRules;
use crate::profile::{NotReady, SyncDirection, SyncPair};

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

    pub(super) fn build(&self) -> DiffTree {
        self.build_filtered(FilterRules::default())
    }

    /// With `filter` - the pair's own filter.
    fn build_filtered(&self, filter: FilterRules) -> DiffTree {
        let pair = SyncPair {
            source: Some(self.source.clone()),
            destination: Some(self.destination.clone()),
            direction: SyncDirection::OneWay,
            filter,
            ..SyncPair::default()
        };
        build(
            &pair,
            &FilterRules::default(),
            None,
            &TimeSizeComparer,
            &CancelToken::new(),
            &AtomicU64::new(0),
        )
        .unwrap()
    }

    fn sync(&self, tree: &DiffTree, selection: &Selection) -> Result<SyncReport, SyncError> {
        self.sync_with(tree, selection, &Deleter::default())
    }

    fn sync_with(
        &self,
        tree: &DiffTree,
        selection: &Selection,
        disposer: &dyn Disposer,
    ) -> Result<SyncReport, SyncError> {
        sync(
            tree,
            selection,
            disposer,
            &CancelToken::new(),
            &SyncProgress::default(),
        )
    }

    fn dest(&self, relative: &str) -> PathBuf {
        self.destination.join(relative)
    }
}

const BASE_SECS: u64 = 1_700_000_000;

fn time(secs: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(BASE_SECS + secs)
}

pub(super) fn write(root: &Path, relative: &str, content: &str, secs: u64) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, content).unwrap();
    File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(time(secs))
        .unwrap();
}

pub(super) fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap()
}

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

pub(super) fn id(tree: &DiffTree, path: &str) -> NodeId {
    find(tree, path).id()
}

/// Removes for good - the tests leave the trash alone - and remembers what; `fail` - the names it
/// refuses, `meanwhile` - a change to the disk on the first call.
#[derive(Default)]
pub(super) struct Deleter {
    removed: Mutex<Vec<PathBuf>>,
    fail: Vec<&'static str>,
    meanwhile: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

impl Disposer for Deleter {
    fn dispose(&self, _side: Side, path: &Path, _relative: &Path) -> io::Result<()> {
        if let Some(change) = self.meanwhile.lock().unwrap().take() {
            change();
        }
        let name = path.file_name().unwrap().to_str().unwrap();
        if self.fail.contains(&name) {
            return Err(io::Error::other("refused"));
        }
        self.removed.lock().unwrap().push(path.to_path_buf());
        if path.is_dir() {
            fs::remove_dir_all(path)
        } else {
            fs::remove_file(path)
        }
    }

    /// As for good: the copy replaces it.
    fn before_replace(&self, _side: Side, _path: &Path, _relative: &Path) -> io::Result<()> {
        Ok(())
    }
}

/// Everything in a folder, at any depth, as `/`-joined paths.
pub(super) fn listing(root: &Path) -> Vec<String> {
    let mut all: Vec<String> = walkdir::WalkDir::new(root)
        .min_depth(1)
        .into_iter()
        .map(|entry| {
            let entry = entry.unwrap();
            let relative = entry.path().strip_prefix(root).unwrap();
            relative.to_string_lossy().replace('\\', "/")
        })
        .collect();
    all.sort();
    all
}

// --- the selection ---

#[test]
fn nothing_is_excluded_at_first() {
    let f = Fixture::new();
    write(&f.source, "docs/a.txt", "a", 0);
    let tree = f.build();
    let selection = Selection::new(&tree);

    assert_eq!(
        selection.state(&tree, id(&tree, "docs/a.txt")),
        Some(CheckState::Included)
    );
    assert_eq!(
        selection.state(&tree, NodeId::ROOT),
        Some(CheckState::Included)
    );
}

#[test]
fn an_unchanged_node_has_no_checkbox() {
    let f = Fixture::new();
    write(&f.source, "same.txt", "s", 0);
    write(&f.destination, "same.txt", "s", 0);
    let tree = f.build();
    let mut selection = Selection::new(&tree);

    let same = id(&tree, "same.txt");
    assert_eq!(selection.state(&tree, same), None);
    assert!(!selection.toggle(&tree, same));
    // Nothing to sync at all
    assert_eq!(selection.state(&tree, NodeId::ROOT), None);
}

#[test]
fn excluding_a_file_makes_its_folders_partial() {
    let f = Fixture::new();
    write(&f.source, "docs/a.txt", "a", 0);
    write(&f.source, "docs/b.txt", "b", 0);
    let tree = f.build();
    let mut selection = Selection::new(&tree);

    assert!(selection.toggle(&tree, id(&tree, "docs/a.txt")));

    let state = |path| selection.state(&tree, id(&tree, path));
    assert_eq!(state("docs/a.txt"), Some(CheckState::Excluded));
    assert_eq!(state("docs/b.txt"), Some(CheckState::Included));
    assert_eq!(state("docs"), Some(CheckState::Partial));
    assert_eq!(
        selection.state(&tree, NodeId::ROOT),
        Some(CheckState::Partial)
    );
}

#[test]
fn a_new_folder_with_all_its_content_excluded_is_excluded() {
    let f = Fixture::new();
    write(&f.source, "docs/a.txt", "a", 0);
    write(&f.source, "docs/b.txt", "b", 0);
    let tree = f.build();
    let mut selection = Selection::new(&tree);

    selection.toggle(&tree, id(&tree, "docs/a.txt"));
    selection.toggle(&tree, id(&tree, "docs/b.txt"));

    let docs = id(&tree, "docs");
    assert_eq!(selection.state(&tree, docs), Some(CheckState::Excluded));
    assert!(!selection.is_included(&tree, docs));
    assert_eq!(totals(&tree, &selection), Totals::default());
}

#[test]
fn including_a_file_includes_its_folder() {
    let f = Fixture::new();
    write(&f.source, "docs/a.txt", "a", 0);
    write(&f.source, "docs/b.txt", "b", 0);
    let tree = f.build();
    let mut selection = Selection::new(&tree);
    let docs = id(&tree, "docs");

    selection.toggle(&tree, docs);
    assert_eq!(
        selection.state(&tree, id(&tree, "docs/a.txt")),
        Some(CheckState::Excluded)
    );
    selection.toggle(&tree, id(&tree, "docs/a.txt"));

    assert_eq!(selection.state(&tree, docs), Some(CheckState::Partial));
    assert!(selection.is_included(&tree, docs));
}

/// `(add, delete, update)` of what below a node is synced.
fn included(tree: &DiffTree, selection: &Selection, path: &str) -> (u64, u64, u64) {
    let id = if path.is_empty() {
        NodeId::ROOT
    } else {
        id(tree, path)
    };
    let c = selection.included_changes(tree, id).unwrap();
    (c.add, c.delete, c.update)
}

#[test]
fn the_included_counts_leave_out_the_excluded_by_their_action() {
    let f = Fixture::new();
    write(&f.source, "docs/a.txt", "a", 0);
    write(&f.source, "docs/b.txt", "b", 0);
    write(&f.destination, "docs/c.txt", "c", 0);
    write(&f.source, "docs/d.txt", "new", 0);
    write(&f.destination, "docs/d.txt", "old!", 0);
    let tree = f.build();
    let mut selection = Selection::new(&tree);
    assert_eq!(included(&tree, &selection, "docs"), (2, 1, 1));

    selection.toggle(&tree, id(&tree, "docs/a.txt"));
    selection.toggle(&tree, id(&tree, "docs/c.txt"));

    assert_eq!(included(&tree, &selection, "docs"), (1, 0, 1));
    // The root too - what the header shows
    assert_eq!(included(&tree, &selection, ""), (1, 0, 1));

    selection.toggle(&tree, id(&tree, "docs/c.txt"));
    assert_eq!(included(&tree, &selection, "docs"), (1, 1, 1));
}

#[test]
fn an_excluded_folder_counts_nothing_above_it_and_all_once_included() {
    let f = Fixture::new();
    write(&f.source, "new/a.txt", "a", 0);
    write(&f.source, "new/b.txt", "b", 0);
    write(&f.destination, "old/c.txt", "c", 0);
    let tree = f.build();
    let mut selection = Selection::new(&tree);
    let new = id(&tree, "new");

    selection.toggle(&tree, new);
    // The folder itself and its two files
    assert_eq!(included(&tree, &selection, ""), (0, 2, 0));

    selection.toggle(&tree, id(&tree, "new/a.txt"));
    assert_eq!(included(&tree, &selection, ""), (2, 2, 0));

    selection.toggle(&tree, new);
    assert_eq!(included(&tree, &selection, ""), (3, 2, 0));
    assert_eq!(included(&tree, &selection, "new"), (2, 0, 0));
}

#[test]
fn a_partial_folder_toggles_to_included() {
    let f = Fixture::new();
    write(&f.source, "docs/a.txt", "a", 0);
    write(&f.source, "docs/b.txt", "b", 0);
    let tree = f.build();
    let mut selection = Selection::new(&tree);
    let docs = id(&tree, "docs");

    selection.toggle(&tree, id(&tree, "docs/a.txt"));
    selection.toggle(&tree, docs);

    assert_eq!(selection.state(&tree, docs), Some(CheckState::Included));
    assert_eq!(
        selection.state(&tree, NodeId::ROOT),
        Some(CheckState::Included)
    );
}

#[test]
fn the_totals_count_the_included_nodes_and_bytes() {
    let f = Fixture::new();
    write(&f.source, "docs/a.txt", "aaa", 0);
    write(&f.source, "b.txt", "bb", 0);
    write(&f.destination, "old.txt", "o", 0);
    let tree = f.build();
    let mut selection = Selection::new(&tree);

    assert_eq!(totals(&tree, &selection), Totals { items: 4, bytes: 5 });
    selection.toggle(&tree, id(&tree, "b.txt"));
    assert_eq!(totals(&tree, &selection), Totals { items: 3, bytes: 3 });
}

// --- the sync ---

#[test]
fn the_destination_becomes_a_mirror_of_the_source() {
    let f = Fixture::new();
    write(&f.source, "new/deep/a.txt", "a", 0);
    write(&f.source, "changed.txt", "new", 5);
    write(&f.destination, "changed.txt", "old!", 0);
    write(&f.destination, "gone/x.txt", "x", 0);
    write(&f.destination, "gone.txt", "g", 0);
    write(&f.source, "same.txt", "s", 0);
    write(&f.destination, "same.txt", "s", 0);
    let tree = f.build();

    let report = f.sync(&tree, &Selection::new(&tree)).unwrap();

    assert_eq!(listing(&f.source), listing(&f.destination));
    assert_eq!(read(&f.dest("changed.txt")), "new");
    assert_eq!(read(&f.dest("new/deep/a.txt")), "a");
    // new, deep, a.txt, changed.txt, gone, gone/x.txt, gone.txt
    assert_eq!(
        report,
        SyncReport {
            done: 7,
            ..SyncReport::default()
        }
    );
    // The synced folders show no changes now
    assert!(f.build().summary().is_empty());
}

#[test]
fn a_copy_keeps_the_modification_time() {
    let f = Fixture::new();
    write(&f.source, "a.txt", "a", 42);
    let tree = f.build();

    f.sync(&tree, &Selection::new(&tree)).unwrap();

    let modified = fs::metadata(f.dest("a.txt")).unwrap().modified().unwrap();
    assert_eq!(modified, time(42));
}

#[test]
fn a_destination_gone_since_the_diff_is_not_created() {
    let f = Fixture::new();
    write(&f.source, "a.txt", "a", 0);
    let tree = f.build();
    fs::remove_dir(&f.destination).unwrap();

    let result = f.sync(&tree, &Selection::new(&tree));

    assert!(matches!(
        result,
        Err(SyncError::NotReady(NotReady::DestinationMissing))
    ));
    assert!(!f.destination.exists());
}

#[test]
fn a_folder_is_removed_whole() {
    let f = Fixture::new();
    write(&f.destination, "gone/a.txt", "a", 0);
    write(&f.destination, "gone/b.txt", "b", 0);
    let tree = f.build();
    let deleter = Deleter::default();

    f.sync_with(&tree, &Selection::new(&tree), &deleter)
        .unwrap();

    assert_eq!(*deleter.removed.lock().unwrap(), vec![f.dest("gone")]);
}

#[test]
fn the_excluded_nodes_are_left_as_they_are() {
    let f = Fixture::new();
    write(&f.source, "new.txt", "n", 0);
    write(&f.source, "changed.txt", "new", 5);
    write(&f.destination, "changed.txt", "old!", 0);
    write(&f.destination, "gone/keep.txt", "k", 0);
    write(&f.destination, "gone/drop.txt", "d", 0);
    let tree = f.build();
    let mut selection = Selection::new(&tree);
    for path in ["new.txt", "changed.txt", "gone/keep.txt"] {
        selection.toggle(&tree, id(&tree, path));
    }

    f.sync(&tree, &selection).unwrap();

    assert!(!f.dest("new.txt").exists());
    assert_eq!(read(&f.dest("changed.txt")), "old!");
    // The folder stays for what is kept in it
    assert_eq!(
        listing(&f.destination),
        ["changed.txt", "gone", "gone/keep.txt"]
    );
}

#[test]
fn a_file_replaces_a_folder_and_a_folder_a_file() {
    let f = Fixture::new();
    write(&f.source, "was-folder", "now a file", 0);
    write(&f.destination, "was-folder/inside.txt", "i", 0);
    write(&f.source, "was-file/inside.txt", "i", 0);
    write(&f.destination, "was-file", "a file", 0);
    let tree = f.build();

    let report = f.sync(&tree, &Selection::new(&tree)).unwrap();

    assert!(report.failures.is_empty(), "{report:?}");
    assert_eq!(read(&f.dest("was-folder")), "now a file");
    assert_eq!(read(&f.dest("was-file/inside.txt")), "i");
}

#[test]
fn a_kind_is_replaced_deep_inside_too() {
    let f = Fixture::new();
    write(&f.source, "swap/was-folder", "now a file", 0);
    write(&f.destination, "swap/was-folder/inside.txt", "i", 0);
    write(&f.source, "swap/was-file/inner.txt", "i", 0);
    write(&f.destination, "swap/was-file", "a file", 0);
    let tree = f.build();

    let report = f.sync(&tree, &Selection::new(&tree)).unwrap();

    assert!(report.failures.is_empty(), "{report:?}");
    assert_eq!(read(&f.dest("swap/was-folder")), "now a file");
    assert_eq!(read(&f.dest("swap/was-file/inner.txt")), "i");
}

#[test]
fn nothing_is_done_when_the_folders_changed_since_the_diff() {
    let f = Fixture::new();
    write(&f.source, "a.txt", "a", 0);
    write(&f.source, "b.txt", "b", 0);
    write(&f.destination, "gone.txt", "g", 0);
    let tree = f.build();
    write(&f.source, "b.txt", "b changed", 9);
    fs::remove_file(f.dest("gone.txt")).unwrap();

    let error = f.sync(&tree, &Selection::new(&tree)).unwrap_err();

    assert!(
        matches!(error, SyncError::Outdated { changed: 2 }),
        "{error:?}"
    );
    assert!(listing(&f.destination).is_empty());
}

#[test]
fn a_changed_excluded_node_does_not_stop_the_sync() {
    let f = Fixture::new();
    write(&f.source, "a.txt", "a", 0);
    write(&f.source, "b.txt", "b", 0);
    let tree = f.build();
    let mut selection = Selection::new(&tree);
    selection.toggle(&tree, id(&tree, "b.txt"));
    write(&f.source, "b.txt", "b changed", 9);

    f.sync(&tree, &selection).unwrap();

    assert_eq!(listing(&f.destination), ["a.txt"]);
}

#[test]
fn a_failed_node_does_not_stop_the_others() {
    let f = Fixture::new();
    write(&f.destination, "stuck.txt", "s", 0);
    write(&f.destination, "gone.txt", "g", 0);
    write(&f.source, "a.txt", "a", 0);
    let tree = f.build();
    let deleter = Deleter {
        fail: vec!["stuck.txt"],
        ..Deleter::default()
    };

    let report = f
        .sync_with(&tree, &Selection::new(&tree), &deleter)
        .unwrap();

    assert_eq!(report.done, 2);
    assert_eq!(
        report.failures,
        [SyncFailure {
            path: "stuck.txt".into(),
            reason: FailureReason::Io {
                message: "refused".into()
            },
        }]
    );
    assert_eq!(listing(&f.destination), ["a.txt", "stuck.txt"]);
}

#[test]
fn a_file_changed_during_the_sync_is_left_as_it_is() {
    let f = Fixture::new();
    write(&f.destination, "gone.txt", "g", 0);
    write(&f.source, "a.txt", "a", 0);
    write(&f.source, "b.txt", "b", 0);
    let tree = f.build();
    // Changed after the check before the sync - while the first step is done
    let source = f.source.clone();
    let deleter = Deleter {
        meanwhile: Mutex::new(Some(Box::new(move || write(&source, "b.txt", "b!", 9)))),
        ..Deleter::default()
    };

    let report = f
        .sync_with(&tree, &Selection::new(&tree), &deleter)
        .unwrap();

    assert_eq!(report.done, 2);
    assert_eq!(
        report.failures,
        [SyncFailure {
            path: "b.txt".into(),
            reason: FailureReason::Changed,
        }]
    );
    assert_eq!(listing(&f.destination), ["a.txt"]);
}

#[test]
fn a_folder_that_failed_is_not_filled() {
    let f = Fixture::new();
    write(&f.source, "was-file/inside.txt", "i", 0);
    write(&f.destination, "was-file", "a file", 0);
    let tree = f.build();
    let deleter = Deleter {
        fail: vec!["was-file"],
        ..Deleter::default()
    };

    let report = f
        .sync_with(&tree, &Selection::new(&tree), &deleter)
        .unwrap();

    // One failure - the content is not tried
    assert_eq!(report.failures.len(), 1);
    assert_eq!(report.done, 0);
    assert_eq!(read(&f.dest("was-file")), "a file");
}

#[test]
fn a_cancelled_sync_stops_before_the_next_step() {
    let f = Fixture::new();
    write(&f.source, "a.txt", "a", 0);
    let tree = f.build();
    let cancel = CancelToken::new();
    cancel.cancel();

    let report = sync(
        &tree,
        &Selection::new(&tree),
        &Deleter::default(),
        &cancel,
        &SyncProgress::default(),
    )
    .unwrap();

    assert!(report.cancelled);
    assert!(listing(&f.destination).is_empty());
}

#[test]
fn the_progress_ends_at_the_totals() {
    let f = Fixture::new();
    write(&f.source, "docs/a.txt", "aaa", 0);
    write(&f.destination, "gone.txt", "g", 0);
    let tree = f.build();
    let progress = SyncProgress::default();

    sync(
        &tree,
        &Selection::new(&tree),
        &Deleter::default(),
        &CancelToken::new(),
        &progress,
    )
    .unwrap();

    assert_eq!(
        progress.snapshot(),
        ProgressSnapshot {
            items_done: 3,
            items_total: 3,
            bytes_done: 3,
            bytes_total: 3,
        }
    );
}

#[test]
fn a_read_only_file_is_copied_and_replaced() {
    let f = Fixture::new();
    write(&f.source, "ro.txt", "first", 0);
    let set_read_only = |path: &Path, value: bool| {
        let mut permissions = fs::metadata(path).unwrap().permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        permissions.set_readonly(value);
        fs::set_permissions(path, permissions).unwrap();
    };
    set_read_only(&f.source.join("ro.txt"), true);
    let tree = f.build();
    f.sync(&tree, &Selection::new(&tree)).unwrap();
    assert!(
        fs::metadata(f.dest("ro.txt"))
            .unwrap()
            .permissions()
            .readonly()
    );

    set_read_only(&f.source.join("ro.txt"), false);
    write(&f.source, "ro.txt", "second", 5);
    let tree = f.build();
    let report = f.sync(&tree, &Selection::new(&tree)).unwrap();

    assert!(report.failures.is_empty(), "{report:?}");
    assert_eq!(read(&f.dest("ro.txt")), "second");
    set_read_only(&f.dest("ro.txt"), false);
}

// --- copying one file ---

#[test]
fn a_cancelled_copy_leaves_nothing_behind() {
    let f = Fixture::new();
    let big = f.source.join("big.bin");
    fs::write(&big, vec![7u8; CHUNK_SIZE * 3]).unwrap();
    let target = f.dest("big.bin");
    let cancel = CancelToken::new();
    let mut buffer = vec![0; CHUNK_SIZE];

    let result = copy_file(
        &big,
        &target,
        &mut buffer,
        &cancel,
        &mut |_| cancel.cancel(),
        &mut || Ok(()),
    );

    assert!(matches!(result, Err(CopyError::Cancelled)));
    assert!(listing(&f.destination).is_empty());
}

#[test]
fn a_copy_leaves_no_temporary_files() {
    let f = Fixture::new();
    let big = f.source.join("big.bin");
    fs::write(&big, vec![7u8; CHUNK_SIZE * 2 + 5]).unwrap();
    let mut copied = 0;

    copy_file(
        &big,
        &f.dest("big.bin"),
        &mut vec![0; CHUNK_SIZE],
        &CancelToken::new(),
        &mut |n| copied += n,
        &mut || Ok(()),
    )
    .unwrap();

    assert_eq!(copied, (CHUNK_SIZE * 2 + 5) as u64);
    assert_eq!(listing(&f.destination), ["big.bin"]);
    assert!(!listing(&f.destination)[0].starts_with(TEMP_PREFIX));
}

#[test]
fn a_folder_of_the_filter_is_left_alone_on_both_sides() {
    let f = Fixture::new();
    write(&f.source, "cache/new.txt", "new", 0);
    write(&f.destination, "cache/old.txt", "old", 0);
    write(&f.source, "a.txt", "a", 0);

    let tree = f.build_filtered(FilterRules {
        folders: vec![PathBuf::from("cache")],
        ..FilterRules::default()
    });
    f.sync(&tree, &Selection::new(&tree)).unwrap();

    assert_eq!(read(&f.dest("a.txt")), "a");
    assert_eq!(read(&f.dest("cache/old.txt")), "old");
    assert!(!f.dest("cache/new.txt").exists());
}

#[test]
fn a_file_of_the_filter_is_left_alone_on_both_sides() {
    let f = Fixture::new();
    write(&f.source, "notes.txt", "new notes", 0);
    write(&f.destination, "notes.txt", "old notes", 0);
    write(&f.source, "a/new.tmp", "new", 0);
    write(&f.destination, "old.TMP", "old", 0);
    write(&f.source, "a.txt", "a", 0);

    let tree = f.build_filtered(FilterRules {
        files: vec![PathBuf::from("notes.txt")],
        masks: vec!["*.tmp".into()],
        ..FilterRules::default()
    });
    f.sync(&tree, &Selection::new(&tree)).unwrap();

    assert_eq!(read(&f.dest("a.txt")), "a");
    assert_eq!(read(&f.dest("notes.txt")), "old notes");
    assert_eq!(read(&f.dest("old.TMP")), "old");
    assert!(!f.dest("a/new.tmp").exists());
}
