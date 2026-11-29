//! Where the deleted and the replaced files of a sync go, on real folders: for good, a trash (a folder in
//! the tests - the system's is left alone), the versions folder with every naming, a taken name, another
//! drive, a read-only file.

use std::fs::{self, File};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::AtomicU64;
use std::time::{Duration, SystemTime};

use tempfile::TempDir;
use time::OffsetDateTime;
use time::macros::datetime;

use super::*;
use crate::cancel::CancelToken;
use crate::diff::{TimeSizeComparer, build};
use crate::profile::SyncPair;

/// The time of the sync in the tests - its stamp is `2026-11-24_101500`.
const AT: OffsetDateTime = datetime!(2026-11-24 10:15:00 UTC);
const STAMP: &str = "2026-11-24_101500";

const BASE_SECS: u64 = 1_700_000_000;

fn time(secs: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(BASE_SECS + secs)
}

fn write(root: &Path, relative: &str, content: &str, secs: u64) {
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

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap()
}

fn modified(path: &Path) -> SystemTime {
    fs::metadata(path).unwrap().modified().unwrap()
}

fn set_read_only(path: &Path) {
    let mut permissions = fs::metadata(path).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(path, permissions).unwrap();
}

/// Everything in a folder, at any depth, as `/`-joined paths.
fn listing(root: &Path) -> Vec<String> {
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

/// A source, a destination, a versions folder and a trash folder, side by side.
struct Folders {
    _dir: TempDir,
    source: PathBuf,
    destination: PathBuf,
    versions: PathBuf,
    bin: PathBuf,
}

impl Folders {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = |name: &str| {
            let path = dir.path().join(name);
            fs::create_dir(&path).unwrap();
            path
        };
        Self {
            source: path("source"),
            destination: path("destination"),
            versions: path("versions"),
            bin: path("bin"),
            _dir: dir,
        }
    }

    /// Every case at once: a file and a folder deleted, a file replaced, a file in place of a folder and a
    /// folder in place of a file, a file added, one unchanged.
    fn with_every_case() -> Self {
        let f = Self::new();
        let (s, d) = (&f.source, &f.destination);
        write(s, "keep.txt", "keep", 0);
        write(d, "keep.txt", "keep", 0);
        write(s, "added.txt", "added", 0);
        write(d, "old.txt", "old", 1);
        write(d, "gone/a.txt", "gone a", 2);
        write(d, "gone/sub/b.txt", "gone b", 3);
        write(s, "docs/report.txt", "new report", 9);
        write(d, "docs/report.txt", "old report", 4);
        write(s, "was-file/inner.txt", "inner", 0);
        write(d, "was-file", "a file", 5);
        write(s, "was-folder", "now a file", 0);
        write(d, "was-folder/x.txt", "x", 6);
        f
    }

    fn sync(&self, disposer: &dyn Disposer) -> SyncReport {
        let pair = SyncPair {
            source: Some(self.source.clone()),
            destination: Some(self.destination.clone()),
            ..SyncPair::default()
        };
        let tree = build(
            &pair,
            &crate::filter::FilterRules::default(),
            None,
            &TimeSizeComparer,
            &CancelToken::new(),
            &AtomicU64::new(0),
        )
        .unwrap();
        sync(
            &tree,
            &Selection::new(&tree),
            disposer,
            &CancelToken::new(),
            &SyncProgress::default(),
        )
        .unwrap()
    }

    fn versions_of(&self, naming: VersionNaming) -> VersionsDisposer {
        VersionsDisposer::new(self.versions.clone(), naming, AT)
    }

    /// The destination is a mirror of the source after any mode.
    fn assert_mirrored(&self, report: &SyncReport) {
        assert!(report.failures.is_empty(), "{:?}", report.failures);
        assert_eq!(listing(&self.destination), listing(&self.source));
        assert_eq!(
            read(&self.destination.join("docs/report.txt")),
            "new report"
        );
        assert_eq!(read(&self.destination.join("was-folder")), "now a file");
    }
}

/// A trash in a folder: what it gets is moved there by its name.
struct FolderBin(PathBuf);

impl Bin for FolderBin {
    fn put(&self, path: &Path) -> io::Result<()> {
        fs::rename(path, self.0.join(path.file_name().unwrap()))
    }
}

/// Another drive: no file can be renamed into the versions folder - it is copied.
#[derive(Default)]
struct OtherDrive {
    refused: Mutex<u32>,
}

impl Rename for OtherDrive {
    fn rename(&self, _from: &Path, _to: &Path) -> io::Result<()> {
        *self.refused.lock().unwrap() += 1;
        Err(io::Error::from(ErrorKind::CrossesDevices))
    }
}

/// A rename that fails for another reason - the file stays where it is.
struct Refusing;

impl Rename for Refusing {
    fn rename(&self, _from: &Path, _to: &Path) -> io::Result<()> {
        Err(io::Error::other("refused"))
    }
}

// --- for good ---

#[test]
fn for_good_the_deleted_and_the_replaced_are_gone() {
    let f = Folders::with_every_case();

    let report = f.sync(&PermanentDisposer);

    f.assert_mirrored(&report);
    assert!(listing(&f.versions).is_empty());
    assert!(listing(&f.bin).is_empty());
}

#[test]
fn for_good_a_read_only_file_is_deleted_and_replaced() {
    let f = Folders::new();
    write(&f.destination, "locked.txt", "locked", 0);
    set_read_only(&f.destination.join("locked.txt"));
    write(&f.source, "replaced.txt", "new", 9);
    write(&f.destination, "replaced.txt", "old", 0);
    set_read_only(&f.destination.join("replaced.txt"));

    let report = f.sync(&PermanentDisposer);

    assert!(report.failures.is_empty(), "{:?}", report.failures);
    assert_eq!(listing(&f.destination), ["replaced.txt"]);
    assert_eq!(read(&f.destination.join("replaced.txt")), "new");
}

// --- the trash ---

#[test]
fn the_trash_gets_the_deleted_and_the_replaced() {
    let f = Folders::with_every_case();

    let report = f.sync(&TrashDisposer::new(FolderBin(f.bin.clone())));

    f.assert_mirrored(&report);
    assert_eq!(
        listing(&f.bin),
        [
            "gone",
            "gone/a.txt",
            "gone/sub",
            "gone/sub/b.txt",
            "old.txt",
            "report.txt",
            "was-file",
            "was-folder",
            "was-folder/x.txt",
        ]
    );
    assert_eq!(read(&f.bin.join("report.txt")), "old report");
    assert_eq!(read(&f.bin.join("was-file")), "a file");
    assert!(listing(&f.versions).is_empty());
}

#[test]
fn a_file_the_trash_refuses_is_left_and_reported() {
    struct Full;
    impl Bin for Full {
        fn put(&self, _path: &Path) -> io::Result<()> {
            Err(io::Error::other("the trash is full"))
        }
    }
    let f = Folders::new();
    write(&f.source, "report.txt", "new", 9);
    write(&f.destination, "report.txt", "old", 0);

    let report = f.sync(&TrashDisposer::new(Full));

    assert_eq!(report.failures.len(), 1);
    assert_eq!(read(&f.destination.join("report.txt")), "old");
}

// --- the versions folder: every naming ---

#[test]
fn only_the_latest_keeps_the_names_under_the_side() {
    let f = Folders::with_every_case();

    let report = f.sync(&f.versions_of(VersionNaming::Replace));

    f.assert_mirrored(&report);
    assert_eq!(
        listing(&f.versions),
        [
            "dest",
            "dest/docs",
            "dest/docs/report.txt",
            "dest/gone",
            "dest/gone/a.txt",
            "dest/gone/sub",
            "dest/gone/sub/b.txt",
            "dest/old.txt",
            "dest/was-file",
            "dest/was-folder",
            "dest/was-folder/x.txt",
        ]
    );
    let versions = f.versions.join("dest");
    assert_eq!(read(&versions.join("docs/report.txt")), "old report");
    assert_eq!(read(&versions.join("gone/sub/b.txt")), "gone b");
    assert_eq!(read(&versions.join("was-file")), "a file");
    assert_eq!(modified(&versions.join("old.txt")), time(1));
}

#[test]
fn the_time_in_the_file_name_stamps_every_file() {
    let f = Folders::with_every_case();

    let report = f.sync(&f.versions_of(VersionNaming::TimestampFile));

    f.assert_mirrored(&report);
    let stamped = |name: &str| name.replace("{}", STAMP);
    let expected: Vec<String> = [
        "dest",
        "dest/docs",
        "dest/docs/report_{}.txt",
        "dest/gone",
        "dest/gone/a_{}.txt",
        "dest/gone/sub",
        "dest/gone/sub/b_{}.txt",
        "dest/old_{}.txt",
        "dest/was-file_{}",
        "dest/was-folder",
        "dest/was-folder/x_{}.txt",
    ]
    .iter()
    .map(|name| stamped(name))
    .collect();
    assert_eq!(listing(&f.versions), expected);
    assert_eq!(
        read(&f.versions.join(stamped("dest/docs/report_{}.txt"))),
        "old report"
    );
}

#[test]
fn a_folder_for_the_sync_holds_the_side_and_the_tree() {
    let f = Folders::with_every_case();

    let report = f.sync(&f.versions_of(VersionNaming::TimestampFolder));

    f.assert_mirrored(&report);
    let expected: Vec<String> = [
        "",
        "/dest",
        "/dest/docs",
        "/dest/docs/report.txt",
        "/dest/gone",
        "/dest/gone/a.txt",
        "/dest/gone/sub",
        "/dest/gone/sub/b.txt",
        "/dest/old.txt",
        "/dest/was-file",
        "/dest/was-folder",
        "/dest/was-folder/x.txt",
    ]
    .iter()
    .map(|name| format!("{STAMP}{name}"))
    .collect();
    assert_eq!(listing(&f.versions), expected);
    assert_eq!(
        read(&f.versions.join(STAMP).join("dest/docs/report.txt")),
        "old report"
    );
}

#[test]
fn no_name_made_has_a_space() {
    for naming in [
        VersionNaming::Replace,
        VersionNaming::TimestampFile,
        VersionNaming::TimestampFolder,
    ] {
        let f = Folders::with_every_case();
        f.sync(&f.versions_of(naming));
        for name in listing(&f.versions) {
            assert!(!name.contains(' '), "{naming:?}: {name}");
        }
    }
}

// --- the versions folder: a name taken ---

#[test]
fn only_the_latest_replaces_an_older_version() {
    let f = Folders::new();
    write(&f.destination, "old.txt", "this time", 0);
    write(&f.versions, "dest/old.txt", "the time before", 0);

    f.sync(&f.versions_of(VersionNaming::Replace));

    assert_eq!(listing(&f.versions), ["dest", "dest/old.txt"]);
    assert_eq!(read(&f.versions.join("dest/old.txt")), "this time");
}

#[test]
fn a_taken_stamped_name_is_numbered() {
    for (naming, taken, numbered) in [
        (
            VersionNaming::TimestampFile,
            format!("dest/old_{STAMP}.txt"),
            format!("dest/old_{STAMP}_2.txt"),
        ),
        (
            VersionNaming::TimestampFolder,
            format!("{STAMP}/dest/old.txt"),
            format!("{STAMP}/dest/old_2.txt"),
        ),
    ] {
        let f = Folders::new();
        write(&f.destination, "old.txt", "this time", 0);
        write(&f.versions, &taken, "the same second before", 0);

        f.sync(&f.versions_of(naming));

        assert_eq!(read(&f.versions.join(&taken)), "the same second before");
        assert_eq!(read(&f.versions.join(&numbered)), "this time");
    }
}

#[test]
fn the_next_free_number_is_taken() {
    let f = Folders::new();
    write(&f.destination, "old.txt", "this time", 0);
    for name in [
        format!("dest/old_{STAMP}.txt"),
        format!("dest/old_{STAMP}_2.txt"),
    ] {
        write(&f.versions, &name, "before", 0);
    }

    f.sync(&f.versions_of(VersionNaming::TimestampFile));

    assert_eq!(
        read(&f.versions.join(format!("dest/old_{STAMP}_3.txt"))),
        "this time"
    );
}

// --- the versions folder: another drive, a read-only file, a refusal ---

#[test]
fn to_another_drive_the_files_are_copied_with_their_time_and_removed() {
    let f = Folders::with_every_case();
    let drive = OtherDrive::default();

    let report = f.sync(&VersionsDisposer::with_rename(
        f.versions.clone(),
        VersionNaming::Replace,
        AT,
        &drive,
    ));

    f.assert_mirrored(&report);
    // Every file kept was refused a rename: old, gone a and b, report, was-file, x
    assert_eq!(*drive.refused.lock().unwrap(), 6);
    let versions = f.versions.join("dest");
    assert_eq!(read(&versions.join("docs/report.txt")), "old report");
    assert_eq!(read(&versions.join("gone/sub/b.txt")), "gone b");
    assert_eq!(modified(&versions.join("docs/report.txt")), time(4));
    assert_eq!(modified(&versions.join("gone/sub/b.txt")), time(3));
}

#[test]
fn a_read_only_file_goes_to_the_versions_and_stays_read_only() {
    for to_another_drive in [false, true] {
        let f = Folders::new();
        write(&f.destination, "locked.txt", "locked", 0);
        set_read_only(&f.destination.join("locked.txt"));
        let drive = OtherDrive::default();
        let report = if to_another_drive {
            f.sync(&VersionsDisposer::with_rename(
                f.versions.clone(),
                VersionNaming::Replace,
                AT,
                &drive,
            ))
        } else {
            f.sync(&f.versions_of(VersionNaming::Replace))
        };

        assert!(report.failures.is_empty(), "{:?}", report.failures);
        assert!(listing(&f.destination).is_empty());
        let kept = f.versions.join("dest/locked.txt");
        assert_eq!(read(&kept), "locked");
        assert!(fs::metadata(&kept).unwrap().permissions().readonly());
    }
}

#[test]
fn a_file_not_moved_is_left_in_place_and_reported() {
    let f = Folders::new();
    write(&f.destination, "old.txt", "old", 0);
    write(&f.source, "report.txt", "new", 9);
    write(&f.destination, "report.txt", "old report", 0);

    let report = f.sync(&VersionsDisposer::with_rename(
        f.versions.clone(),
        VersionNaming::Replace,
        AT,
        Refusing,
    ));

    assert_eq!(report.failures.len(), 2);
    assert_eq!(read(&f.destination.join("old.txt")), "old");
    assert_eq!(read(&f.destination.join("report.txt")), "old report");
}

impl<R: Rename> Rename for &R {
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        (*self).rename(from, to)
    }
}
