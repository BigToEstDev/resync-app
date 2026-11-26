//! How the file system tells names apart: without the case where it ignores it (Windows, macOS).

use std::ffi::{OsStr, OsString};
use std::path::{Component, Path};

/// Whether the file systems of this OS ignore the case of names by default.
pub const CASE_INSENSITIVE: bool = cfg!(any(windows, target_os = "macos"));

/// The key two names are compared by: `File.txt` and `file.txt` are one name where the case is ignored.
/// Elsewhere the name as it is - also a name that is not valid Unicode.
pub fn name_key(name: &OsStr) -> OsString {
    if CASE_INSENSITIVE {
        name.to_string_lossy().to_lowercase().into()
    } else {
        name.to_os_string()
    }
}

/// The parts of a path for comparing it: without `.` and trailing separators, each by [`name_key`].
/// Lexical only - the folders may be on a drive that is not connected now.
pub fn path_key(path: &Path) -> Vec<OsString> {
    path.components()
        .filter(|c| !matches!(c, Component::CurDir))
        .map(|c| name_key(c.as_os_str()))
        .collect()
}

/// How two paths, as [`path_key`]s, stand to each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Relation {
    Same,
    /// The first is inside the second.
    Inside,
    /// The second is inside the first.
    Holds,
    Apart,
}

pub fn relation(a: &[OsString], b: &[OsString]) -> Relation {
    if a == b {
        Relation::Same
    } else if a.starts_with(b) {
        Relation::Inside
    } else if b.starts_with(a) {
        Relation::Holds
    } else {
        Relation::Apart
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_case_counts_only_where_the_file_system_keeps_it() {
        let same = name_key(OsStr::new("File.TXT")) == name_key(OsStr::new("file.txt"));
        assert_eq!(same, CASE_INSENSITIVE);
    }

    #[test]
    fn paths_are_compared_by_their_parts() {
        let key = |p: &str| path_key(Path::new(p));
        assert_eq!(relation(&key("/a/./b/"), &key("/a/b")), Relation::Same);
        assert_eq!(relation(&key("/a/b/c"), &key("/a/b")), Relation::Inside);
        assert_eq!(relation(&key("/a"), &key("/a/b")), Relation::Holds);
        // A common prefix of the name is not nesting
        assert_eq!(relation(&key("/a/b"), &key("/a/bc")), Relation::Apart);
    }
}
