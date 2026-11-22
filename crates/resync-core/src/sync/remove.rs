//! Removing a file or a folder from the destination.

use std::io;
use std::path::Path;

/// How the sync removes what is not in the source. The trash now; a backup folder can be another
/// implementation later.
pub trait Remover: Send + Sync {
    /// Removes a file, or a folder with all it holds.
    fn remove(&self, path: &Path) -> io::Result<()>;
}

/// Into the trash of the system (the Recycle Bin on Windows): a mistake can be undone.
#[derive(Debug, Clone, Copy, Default)]
pub struct TrashRemover;

impl Remover for TrashRemover {
    fn remove(&self, path: &Path) -> io::Result<()> {
        trash::delete(path).map_err(io::Error::other)
    }
}
