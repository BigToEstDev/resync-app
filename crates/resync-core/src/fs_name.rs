//! How the file system tells names apart: without the case where it ignores it (Windows, macOS).

use std::ffi::{OsStr, OsString};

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_case_counts_only_where_the_file_system_keeps_it() {
        let same = name_key(OsStr::new("File.TXT")) == name_key(OsStr::new("file.txt"));
        assert_eq!(same, CASE_INSENSITIVE);
    }
}
