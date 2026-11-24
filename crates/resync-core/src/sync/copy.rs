//! Copying one file: into a temporary file next to the target, then renamed over it at once - the
//! target is never half-written.

use std::fs::{self, File, FileTimes};
use std::io::{self, ErrorKind, Read, Write};
use std::path::Path;

use tempfile::Builder;

use crate::cancel::CancelToken;

/// How much is read and written at a time: the cancel and the progress are checked between the chunks.
pub const CHUNK_SIZE: usize = 1024 * 1024;

/// The start of the names of the temporary files - seen in the destination if the app stops mid-copy.
pub const TEMP_PREFIX: &str = ".resync-";

#[derive(Debug)]
pub(crate) enum CopyError {
    Cancelled,
    Io(io::Error),
}

impl From<io::Error> for CopyError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// Copies `source` to `target`, replacing a file there: the content, the modification time and the
/// permissions. `buffer` is reused between files; `copied` gets the bytes of each chunk; `before_replace`
/// takes away a file at `target` right before the copy takes its place. On an error or a cancel the
/// temporary file is removed and the target is as it was.
pub(crate) fn copy_file(
    source: &Path,
    target: &Path,
    buffer: &mut [u8],
    cancel: &CancelToken,
    copied: &mut dyn FnMut(u64),
    before_replace: &mut dyn FnMut() -> io::Result<()>,
) -> Result<(), CopyError> {
    let mut input = File::open(source)?;
    let metadata = input.metadata()?;
    let folder = target
        .parent()
        .ok_or_else(|| io::Error::from(ErrorKind::InvalidInput))?;
    let mut temp = Builder::new().prefix(TEMP_PREFIX).tempfile_in(folder)?;

    loop {
        if cancel.is_cancelled() {
            return Err(CopyError::Cancelled);
        }
        let read = match input.read(buffer) {
            Ok(0) => break,
            Ok(read) => read,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(e.into()),
        };
        temp.write_all(&buffer[..read])?;
        copied(read as u64);
    }

    // After the last write - a write changes the time again
    if let Ok(modified) = metadata.modified() {
        temp.as_file()
            .set_times(FileTimes::new().set_modified(modified))?;
    }
    temp.as_file().sync_all()?;
    if fs::symlink_metadata(target).is_ok() {
        before_replace()?;
    }
    allow_replace(target)?;
    temp.persist(target).map_err(|e| e.error)?;
    // The rename makes the temporary file a normal one: the permissions go after it
    fs::set_permissions(target, metadata.permissions())?;
    Ok(())
}

/// Windows does not rename over - nor remove - a read-only file; elsewhere the folder's permissions decide.
#[cfg(windows)]
pub(crate) fn allow_replace(target: &Path) -> io::Result<()> {
    match fs::symlink_metadata(target) {
        Ok(metadata) if metadata.permissions().readonly() => {
            let mut permissions = metadata.permissions();
            #[expect(
                clippy::permissions_set_readonly_false,
                reason = "on Windows it only clears the read-only attribute"
            )]
            permissions.set_readonly(false);
            fs::set_permissions(target, permissions)
        }
        _ => Ok(()),
    }
}

#[cfg(not(windows))]
pub(crate) fn allow_replace(_target: &Path) -> io::Result<()> {
    Ok(())
}
