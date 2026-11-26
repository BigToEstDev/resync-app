//! What the scan of one side of a pair does not look into.

use std::collections::HashSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::fs_name::{Relation, path_key, relation};

/// The folders of one side not scanned: the pair's own and the global ones inside its root - each by
/// its path from the root.
#[derive(Debug, Default)]
pub struct SideFilter {
    folders: HashSet<Vec<OsString>>,
}

impl SideFilter {
    pub fn new(root: &Path, global: &[PathBuf], own: &[PathBuf]) -> Self {
        let root = path_key(root);
        let global = global.iter().filter_map(|folder| {
            let key = path_key(folder);
            (relation(&key, &root) == Relation::Inside).then(|| key[root.len()..].to_vec())
        });
        Self {
            folders: own.iter().map(|f| path_key(f)).chain(global).collect(),
        }
    }

    /// Whether the folder at `relative` - its path from the root - is not scanned.
    pub fn holds(&self, relative: &Path) -> bool {
        !self.folders.is_empty() && self.folders.contains(&path_key(relative))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_own_and_the_global_folders_of_the_root_are_held() {
        let filter = SideFilter::new(
            Path::new("/data/docs"),
            &[
                PathBuf::from("/data/docs/a/cache"),
                PathBuf::from("/data/other"),
            ],
            &[PathBuf::from("node_modules")],
        );
        assert!(filter.holds(Path::new("node_modules")));
        assert!(filter.holds(&PathBuf::from("a").join("cache")));
        assert!(!filter.holds(Path::new("a")));
        assert!(!filter.holds(&PathBuf::from("a").join("node_modules")));
        assert!(!filter.holds(Path::new("other")));
    }

    #[cfg(windows)]
    #[test]
    fn the_case_is_ignored_on_windows() {
        let filter = SideFilter::new(Path::new(r"D:\Docs"), &[], &[PathBuf::from("Cache")]);
        assert!(filter.holds(Path::new("cache")));
    }
}
