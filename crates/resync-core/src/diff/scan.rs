//! Reading one folder into memory: what is in it, at any depth.

use std::collections::HashMap;
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use walkdir::WalkDir;

use super::{DiffError, FileMeta};
use crate::filter::SideFilter;
use crate::fs_name::name_key;

/// The content of a folder, by [`name_key`] - so that the two sides are matched as the file system does.
#[derive(Debug, Default)]
pub(super) struct ScanDir {
    pub entries: HashMap<OsString, ScanEntry>,
}

#[derive(Debug)]
pub(super) struct ScanEntry {
    pub name: OsString,
    pub kind: ScanKind,
}

#[derive(Debug)]
pub(super) enum ScanKind {
    File(FileMeta),
    Dir(ScanDir),
    Link,
    /// A folder of the filter - its content is not read - or a file of it - its data is not.
    Filtered {
        is_dir: bool,
    },
    /// A folder whose content, or an entry whose data, could not be read.
    Unreadable {
        is_dir: bool,
        message: String,
    },
}

/// Reads the folder `root`, which exists. Links are not followed; what cannot be read inside is an
/// [`ScanKind::Unreadable`] entry, the scan goes on; a folder or a file of `filter` is a
/// [`ScanKind::Filtered`] entry, not looked into - by its path from `base`, the root of the side `root`
/// is in (or is). `scanned` grows by one per entry, for the progress.
pub(super) fn scan(
    root: &Path,
    base: &Path,
    filter: &SideFilter,
    stop: &(dyn Fn() -> bool + Sync),
    scanned: &AtomicU64,
) -> Result<ScanDir, DiffError> {
    let mut stack = Stack::default();

    let mut walk = WalkDir::new(root).follow_links(false).into_iter();
    while let Some(item) = walk.next() {
        if stop() {
            return Err(DiffError::Cancelled);
        }
        match item {
            Ok(entry) if entry.depth() == 0 => {
                stack.open(entry.path().to_path_buf(), OsString::new())
            }
            Ok(entry) => {
                scanned.fetch_add(1, Ordering::Relaxed);
                stack.close_to(entry.depth());
                let file_type = entry.file_type();
                let kind = if file_type.is_symlink() {
                    ScanKind::Link
                } else if file_type.is_dir()
                    && in_filter(base, entry.path(), |r| filter.holds_folder(r))
                {
                    walk.skip_current_dir();
                    ScanKind::Filtered { is_dir: true }
                } else if file_type.is_dir() {
                    stack.open(entry.path().to_path_buf(), entry.file_name().to_os_string());
                    continue;
                } else if in_filter(base, entry.path(), |r| filter.holds_file(r)) {
                    ScanKind::Filtered { is_dir: false }
                } else {
                    match entry.metadata() {
                        Ok(metadata) => ScanKind::File(FileMeta::from(&metadata)),
                        Err(e) => unreadable(false, &e.into()),
                    }
                };
                stack.add(entry.file_name().to_os_string(), kind);
            }
            Err(error) => {
                let path = error.path().map(Path::to_path_buf);
                let error = io::Error::from(error);
                match path {
                    // The content of the folder just opened could not be listed
                    Some(path) if stack.is_open(&path) => stack.fail_current(error),
                    Some(path) if !stack.is_empty() => {
                        let depth = path
                            .strip_prefix(root)
                            .map_or(1, |p| p.components().count());
                        stack.close_to(depth);
                        let name = path.file_name().map(OsString::from).unwrap_or_default();
                        stack.add(name, unreadable(false, &error));
                    }
                    _ => {
                        return Err(DiffError::Unreadable {
                            path: root.to_path_buf(),
                            source: error,
                        });
                    }
                }
            }
        }
    }

    match stack.finish() {
        Some(Frame {
            error: None, dir, ..
        }) => Ok(dir),
        Some(Frame {
            error: Some(source),
            ..
        }) => Err(DiffError::Unreadable {
            path: root.to_path_buf(),
            source,
        }),
        None => Err(DiffError::Unreadable {
            path: root.to_path_buf(),
            source: io::ErrorKind::NotFound.into(),
        }),
    }
}

fn in_filter(root: &Path, path: &Path, holds: impl Fn(&Path) -> bool) -> bool {
    path.strip_prefix(root).is_ok_and(holds)
}

fn unreadable(is_dir: bool, error: &io::Error) -> ScanKind {
    ScanKind::Unreadable {
        is_dir,
        message: error.to_string(),
    }
}

/// A folder being read; it goes into its parent when the walk leaves it.
struct Frame {
    path: PathBuf,
    name: OsString,
    dir: ScanDir,
    error: Option<io::Error>,
}

/// The folders from the root to the one being read: the frame at index `n` holds the entries of depth
/// `n + 1`.
#[derive(Default)]
struct Stack(Vec<Frame>);

impl Stack {
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn is_open(&self, path: &Path) -> bool {
        self.0.last().is_some_and(|frame| frame.path == path)
    }

    fn open(&mut self, path: PathBuf, name: OsString) {
        self.0.push(Frame {
            path,
            name,
            dir: ScanDir::default(),
            error: None,
        });
    }

    fn fail_current(&mut self, error: io::Error) {
        if let Some(frame) = self.0.last_mut() {
            frame.error = Some(error);
        }
    }

    fn add(&mut self, name: OsString, kind: ScanKind) {
        if let Some(frame) = self.0.last_mut() {
            frame
                .dir
                .entries
                .insert(name_key(&name), ScanEntry { name, kind });
        }
    }

    /// Leaves the folders deeper than the parent of an entry of `depth`, putting each into its parent.
    fn close_to(&mut self, depth: usize) {
        while self.0.len() > depth.max(1) {
            let Some(frame) = self.0.pop() else { return };
            let kind = match frame.error {
                Some(error) => unreadable(true, &error),
                None => ScanKind::Dir(frame.dir),
            };
            self.add(frame.name, kind);
        }
    }

    /// The root with all it holds; `None` if the walk never yielded it.
    fn finish(mut self) -> Option<Frame> {
        self.close_to(1);
        self.0.pop()
    }
}
