//! What the scan of one side of a pair leaves out: the folders it does not look into, the files it does
//! not read.

use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use super::{FilterRules, Mask};
use crate::fs_name::{Relation, path_key, relation};

/// The filter of one side: the pair's own rules and the global ones - the folders and the files inside its
/// root, each by its path from the root, and every mask.
#[derive(Debug, Default)]
pub struct SideFilter {
    folders: HashSet<Vec<OsString>>,
    files: HashSet<Vec<OsString>>,
    masks: Vec<Mask>,
}

impl SideFilter {
    pub fn new(root: &Path, global: &FilterRules, own: &FilterRules) -> Self {
        let root = path_key(root);
        let paths = |global: &[PathBuf], own: &[PathBuf]| -> HashSet<Vec<OsString>> {
            let global = global.iter().filter_map(|path| {
                let key = path_key(path);
                (relation(&key, &root) == Relation::Inside).then(|| key[root.len()..].to_vec())
            });
            own.iter()
                .map(|path| path_key(path))
                .chain(global)
                .collect()
        };
        Self {
            folders: paths(&global.folders, &own.folders),
            files: paths(&global.files, &own.files),
            masks: global
                .masks
                .iter()
                .chain(&own.masks)
                .map(|m| Mask::new(m))
                .collect(),
        }
    }

    /// Whether the folder at `relative` - its path from the root - is not scanned.
    pub fn holds_folder(&self, relative: &Path) -> bool {
        !self.folders.is_empty() && self.folders.contains(&path_key(relative))
    }

    /// Whether the file at `relative` - its path from the root - is left out: by its path or by a mask
    /// of its name.
    pub fn holds_file(&self, relative: &Path) -> bool {
        let by_mask = || {
            let name = relative.file_name().map(OsStr::to_string_lossy);
            name.is_some_and(|name| self.masks.iter().any(|mask| mask.matches(&name)))
        };
        (!self.files.is_empty() && self.files.contains(&path_key(relative))) || by_mask()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folders(folders: &[&str]) -> FilterRules {
        FilterRules {
            folders: folders.iter().map(PathBuf::from).collect(),
            ..FilterRules::default()
        }
    }

    #[test]
    fn the_own_and_the_global_folders_of_the_root_are_held() {
        let filter = SideFilter::new(
            Path::new("/data/docs"),
            &folders(&["/data/docs/a/cache", "/data/other"]),
            &folders(&["node_modules"]),
        );
        assert!(filter.holds_folder(Path::new("node_modules")));
        assert!(filter.holds_folder(&PathBuf::from("a").join("cache")));
        assert!(!filter.holds_folder(Path::new("a")));
        assert!(!filter.holds_folder(&PathBuf::from("a").join("node_modules")));
        assert!(!filter.holds_folder(Path::new("other")));
    }

    #[test]
    fn the_own_and_the_global_files_of_the_root_are_held() {
        let global = FilterRules {
            files: vec![
                PathBuf::from("/data/docs/a/secret.txt"),
                PathBuf::from("/data/other.txt"),
            ],
            ..FilterRules::default()
        };
        let own = FilterRules {
            files: vec![PathBuf::from("notes.txt")],
            ..FilterRules::default()
        };
        let filter = SideFilter::new(Path::new("/data/docs"), &global, &own);
        assert!(filter.holds_file(Path::new("notes.txt")));
        assert!(filter.holds_file(&PathBuf::from("a").join("secret.txt")));
        assert!(!filter.holds_file(&PathBuf::from("a").join("notes.txt")));
        assert!(!filter.holds_file(Path::new("other.txt")));
        assert!(!filter.holds_folder(Path::new("notes.txt")));
    }

    #[test]
    fn a_file_is_held_by_a_mask_of_its_name_wherever_it_is() {
        let global = FilterRules {
            masks: vec!["*.tmp".into()],
            ..FilterRules::default()
        };
        let own = FilterRules {
            masks: vec!["Thumbs.db".into()],
            ..FilterRules::default()
        };
        let filter = SideFilter::new(Path::new("/data/docs"), &global, &own);
        assert!(filter.holds_file(Path::new("a.TMP")));
        assert!(filter.holds_file(&PathBuf::from("a").join("b").join("thumbs.db")));
        assert!(!filter.holds_file(Path::new("a.tmp.txt")));
        assert!(!filter.holds_folder(Path::new("cache.tmp")));
    }

    #[cfg(windows)]
    #[test]
    fn the_case_of_a_path_is_ignored_on_windows() {
        let filter = SideFilter::new(
            Path::new(r"D:\Docs"),
            &FilterRules::default(),
            &folders(&["Cache"]),
        );
        assert!(filter.holds_folder(Path::new("cache")));
    }
}
