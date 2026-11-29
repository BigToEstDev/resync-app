//! What becomes of a file or a folder that the sync deletes or replaces - on either side: gone for good,
//! into the trash, into the versions folder ([`super::VersionsDisposer`]).

use std::fs;
use std::io;
use std::path::Path;

use super::copy::allow_replace;
use crate::diff::Side;

/// Takes away what the sync would destroy. `side` - the folder of the pair it is in, `relative` - the
/// path from its root: for a disposer that keeps the tree (the versions folder).
pub trait Disposer: Send + Sync {
    /// A file, or a folder with all it holds, that the sync deletes.
    fn dispose(&self, side: Side, path: &Path, relative: &Path) -> io::Result<()>;

    /// The file at `path` is about to be replaced by the new one: called right before it takes its place.
    /// Kept as a deleted one, unless the disposer says the replace itself is enough.
    fn before_replace(&self, side: Side, path: &Path, relative: &Path) -> io::Result<()> {
        self.dispose(side, path, relative)
    }
}

/// Gone for good: nothing to bring back.
#[derive(Debug, Clone, Copy, Default)]
pub struct PermanentDisposer;

impl Disposer for PermanentDisposer {
    fn dispose(&self, _side: Side, path: &Path, _relative: &Path) -> io::Result<()> {
        remove_any(path)
    }

    /// The new file takes the old one's place - the old one is gone with it.
    fn before_replace(&self, _side: Side, _path: &Path, _relative: &Path) -> io::Result<()> {
        Ok(())
    }
}

/// Where a trash puts what it gets.
pub trait Bin: Send + Sync {
    fn put(&self, path: &Path) -> io::Result<()>;
}

/// The trash of the system (the Recycle Bin on Windows).
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemBin;

impl Bin for SystemBin {
    fn put(&self, path: &Path) -> io::Result<()> {
        trash::delete(path).map_err(io::Error::other)
    }
}

/// Into the trash: a mistake can be undone - the deleted and the replaced alike.
#[derive(Debug, Clone, Copy, Default)]
pub struct TrashDisposer<B = SystemBin> {
    bin: B,
}

impl<B: Bin> TrashDisposer<B> {
    pub fn new(bin: B) -> Self {
        Self { bin }
    }
}

impl<B: Bin> Disposer for TrashDisposer<B> {
    fn dispose(&self, _side: Side, path: &Path, _relative: &Path) -> io::Result<()> {
        self.bin.put(path)
    }
}

/// A file - read-only too - or a folder with all it holds, for good; a link itself, not what it points to.
pub(crate) fn remove_any(path: &Path) -> io::Result<()> {
    if fs::symlink_metadata(path)?.is_dir() {
        fs::remove_dir_all(path)
    } else {
        allow_replace(path)?;
        fs::remove_file(path)
    }
}
