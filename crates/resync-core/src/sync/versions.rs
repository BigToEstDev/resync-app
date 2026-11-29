//! The versions folder: the deleted and the replaced files are moved into it, under the side they came
//! from ([`SOURCE_SIDE`], [`DESTINATION_SIDE`]), the path from the root kept, named as [`VersionNaming`]
//! says. A folder goes file by file - each named by itself. No spaces in the names it makes.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use time::OffsetDateTime;
use time::macros::format_description;

use super::VersionNaming;
use super::copy::allow_replace;
use super::dispose::{Disposer, remove_any};
use crate::diff::Side;

/// The folders of the sides in the versions folder; one way only the destination changes.
pub const SOURCE_SIDE: &str = "source";
pub const DESTINATION_SIDE: &str = "dest";

fn side_folder(side: Side) -> &'static str {
    match side {
        Side::Source => SOURCE_SIDE,
        Side::Destination => DESTINATION_SIDE,
    }
}

/// The time of a sync in the names of its versions: `2026-11-24_101500`.
pub fn version_stamp(at: OffsetDateTime) -> String {
    at.format(format_description!(
        "[year]-[month]-[day]_[hour][minute][second]"
    ))
    .expect("the stamp has only the fields of a date and a time")
}

/// Now in the local time of the system; in UTC when the system's offset cannot be read.
pub fn local_now() -> OffsetDateTime {
    OffsetDateTime::now_local().unwrap_or_else(|e| {
        log::warn!("the local time is not known, the versions are named in UTC: {e}");
        OffsetDateTime::now_utc()
    })
}

/// How a file is moved into the versions folder; another drive is told by
/// [`ErrorKind::CrossesDevices`] - then the file is copied and removed.
pub trait Rename: Send + Sync {
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct FsRename;

impl Rename for FsRename {
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        fs::rename(from, to)
    }
}

/// Into the versions folder `root` of the profile; `stamp` - of the sync, the same for all its files.
pub struct VersionsDisposer<R = FsRename> {
    root: PathBuf,
    naming: VersionNaming,
    stamp: String,
    rename: R,
}

impl VersionsDisposer {
    pub fn new(root: PathBuf, naming: VersionNaming, at: OffsetDateTime) -> Self {
        Self::with_rename(root, naming, at, FsRename)
    }
}

impl<R: Rename> VersionsDisposer<R> {
    pub fn with_rename(
        root: PathBuf,
        naming: VersionNaming,
        at: OffsetDateTime,
        rename: R,
    ) -> Self {
        Self {
            root,
            naming,
            stamp: version_stamp(at),
            rename,
        }
    }

    /// Where the version of the file at `relative` of `side` goes, before a taken name is dealt with.
    fn wanted(&self, side: Side, relative: &Path) -> PathBuf {
        let side = side_folder(side);
        match self.naming {
            VersionNaming::Replace => self.root.join(side).join(relative),
            VersionNaming::TimestampFile => self
                .root
                .join(side)
                .join(with_suffix(relative, &self.stamp)),
            VersionNaming::TimestampFolder => self.root.join(&self.stamp).join(side).join(relative),
        }
    }

    /// The place of the version, its folders made: a taken name is replaced (only the latest is kept) or
    /// numbered: `_2`, `_3`.
    fn place(&self, side: Side, relative: &Path) -> io::Result<PathBuf> {
        let wanted = self.wanted(side, relative);
        if let Some(folder) = wanted.parent() {
            fs::create_dir_all(folder)?;
        }
        if !exists(&wanted) {
            return Ok(wanted);
        }
        if self.naming == VersionNaming::Replace {
            remove_any(&wanted)?;
            return Ok(wanted);
        }
        Ok((2u32..)
            .map(|n| with_suffix(&wanted, &n.to_string()))
            .find(|candidate| !exists(candidate))
            .expect("a free number is found before the numbers run out"))
    }

    fn keep(&self, side: Side, path: &Path, relative: &Path) -> io::Result<()> {
        let target = self.place(side, relative)?;
        match self.rename.rename(path, &target) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == ErrorKind::CrossesDevices => {
                copy_keeping_time(path, &target)?;
                remove_any(path)
            }
            Err(e) => Err(e),
        }
    }
}

impl<R: Rename> Disposer for VersionsDisposer<R> {
    fn dispose(&self, side: Side, path: &Path, relative: &Path) -> io::Result<()> {
        if !fs::symlink_metadata(path)?.is_dir() {
            return self.keep(side, path, relative);
        }
        for entry in walkdir::WalkDir::new(path).min_depth(1) {
            let entry = entry?;
            if entry.file_type().is_dir() {
                continue;
            }
            let inside = entry
                .path()
                .strip_prefix(path)
                .expect("the walk stays inside the folder");
            self.keep(side, entry.path(), &relative.join(inside))?;
        }
        // Only the emptied folders are left
        fs::remove_dir_all(path)
    }
}

fn exists(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

/// `report.txt` + `x` → `report_x.txt`; `.gitignore` → `.gitignore_x`; `README` → `README_x`.
fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let (Some(stem), extension) = (path.file_stem(), path.extension()) else {
        return path.to_path_buf();
    };
    let mut name = OsString::from(stem);
    name.push("_");
    name.push(suffix);
    if let Some(extension) = extension {
        name.push(".");
        name.push(extension);
    }
    path.with_file_name(name)
}

/// To another drive: the content, the modification time, then the permissions (a read-only copy could not
/// get its time).
fn copy_keeping_time(from: &Path, to: &Path) -> io::Result<()> {
    let metadata = fs::metadata(from)?;
    let mut output = File::create(to)?;
    io::copy(&mut File::open(from)?, &mut output)?;
    if let Ok(modified) = metadata.modified() {
        output.set_modified(modified)?;
    }
    output.sync_all()?;
    drop(output);
    allow_replace(to)?;
    fs::set_permissions(to, metadata.permissions())
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::datetime;

    #[test]
    fn the_stamp_has_no_spaces() {
        assert_eq!(
            version_stamp(datetime!(2026-11-24 10:15:00 UTC)),
            "2026-11-24_101500"
        );
    }

    #[test]
    fn a_suffix_goes_before_the_extension() {
        let cases = [
            ("docs/report.txt", "docs/report_x.txt"),
            ("archive.tar.gz", "archive.tar_x.gz"),
            (".gitignore", ".gitignore_x"),
            ("README", "README_x"),
        ];
        for (path, expected) in cases {
            assert_eq!(with_suffix(Path::new(path), "x"), PathBuf::from(expected));
        }
    }
}
