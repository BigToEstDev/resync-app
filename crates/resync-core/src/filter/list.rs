//! Adding a folder to a filter: it is there and is a folder, not in the list yet nor inside a folder of
//! it; the folders of the list inside it go - it holds them now.

use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

use super::FilterError;
use crate::fs_name::{Relation, path_key, relation};

/// The global filter with `folder` (an absolute path) added.
pub fn add_global(list: &[PathBuf], folder: &Path) -> Result<Vec<PathBuf>, FilterError> {
    existing_folder(folder)?;
    insert(list, folder.to_path_buf())
}

/// The filter of a pair with `folder` added - a folder inside `source`, kept as its path from there.
pub fn add_to_pair(
    list: &[PathBuf],
    source: Option<&Path>,
    folder: &Path,
) -> Result<Vec<PathBuf>, FilterError> {
    let source = source.ok_or(FilterError::SourceNotChosen)?;
    let root = path_key(source);
    match relation(&path_key(folder), &root) {
        Relation::Same => return Err(FilterError::Root),
        Relation::Inside => {}
        Relation::Holds | Relation::Apart => return Err(FilterError::Outside),
    }
    existing_folder(folder)?;
    // The names as the folder is spelled, not as the keys are
    let relative = folder
        .components()
        .filter(|c| !matches!(c, Component::CurDir))
        .skip(root.len())
        .collect();
    insert(list, relative)
}

/// The filter without `folder` - as it is in the list, or spelled another way.
pub fn remove(list: &[PathBuf], folder: &Path) -> Vec<PathBuf> {
    let key = path_key(folder);
    list.iter()
        .filter(|added| path_key(added) != key)
        .cloned()
        .collect()
}

/// The folders of the global filter inside `root` - what of it the pair of `root` has.
pub fn global_inside(global: &[PathBuf], root: &Path) -> Vec<PathBuf> {
    let root = path_key(root);
    global
        .iter()
        .filter(|folder| relation(&path_key(folder), &root) == Relation::Inside)
        .cloned()
        .collect()
}

fn insert(list: &[PathBuf], folder: PathBuf) -> Result<Vec<PathBuf>, FilterError> {
    let key = path_key(&folder);
    let mut next = Vec::with_capacity(list.len() + 1);
    for added in list {
        match relation(&key, &path_key(added)) {
            Relation::Same => return Err(FilterError::Duplicate),
            Relation::Inside => return Err(FilterError::InsideAdded),
            Relation::Holds => {}
            Relation::Apart => next.push(added.clone()),
        }
    }
    next.push(folder);
    Ok(next)
}

fn existing_folder(path: &Path) -> Result<(), FilterError> {
    match fs::metadata(path) {
        Ok(metadata) if metadata.is_dir() => Ok(()),
        Ok(_) => Err(FilterError::NotFolder),
        Err(e) if e.kind() == ErrorKind::NotFound => Err(FilterError::Missing),
        Err(source) => Err(FilterError::Unreadable {
            path: path.to_path_buf(),
            source,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Folders {
        _dir: tempfile::TempDir,
        root: PathBuf,
    }

    impl Folders {
        /// `src/a/b`, `src/c`, `other` and the file `src/file.txt`.
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path().to_path_buf();
            for folder in ["src/a/b", "src/c", "other"] {
                fs::create_dir_all(root.join(folder)).unwrap();
            }
            fs::write(root.join("src/file.txt"), "a file").unwrap();
            Self { _dir: dir, root }
        }

        fn path(&self, relative: &str) -> PathBuf {
            self.root.join(relative)
        }
    }

    #[test]
    fn a_folder_is_added_to_the_global_filter() {
        let f = Folders::new();
        let list = add_global(&[], &f.path("src/a")).unwrap();
        let list = add_global(&list, &f.path("other")).unwrap();
        assert_eq!(list, vec![f.path("src/a"), f.path("other")]);
    }

    #[test]
    fn only_an_existing_folder_is_added() {
        let f = Folders::new();
        assert!(matches!(
            add_global(&[], &f.path("gone")),
            Err(FilterError::Missing)
        ));
        assert!(matches!(
            add_global(&[], &f.path("src/file.txt")),
            Err(FilterError::NotFolder)
        ));
    }

    #[test]
    fn a_folder_already_there_or_inside_one_is_refused() {
        let f = Folders::new();
        let list = vec![f.path("src/a")];
        assert!(matches!(
            add_global(&list, &f.path("src/./a/")),
            Err(FilterError::Duplicate)
        ));
        assert!(matches!(
            add_global(&list, &f.path("src/a/b")),
            Err(FilterError::InsideAdded)
        ));
    }

    #[test]
    fn a_folder_holding_added_ones_takes_their_place() {
        let f = Folders::new();
        let list = vec![f.path("src/a/b"), f.path("other"), f.path("src/c")];
        let list = add_global(&list, &f.path("src")).unwrap();
        assert_eq!(list, vec![f.path("other"), f.path("src")]);
    }

    #[test]
    fn a_folder_of_a_pair_is_kept_from_the_source() {
        let f = Folders::new();
        let source = f.path("src");
        let list = add_to_pair(&[], Some(&source), &f.path("src/a/b")).unwrap();
        assert_eq!(list, vec![PathBuf::from("a").join("b")]);
        let list = add_to_pair(&list, Some(&source), &f.path("src/c")).unwrap();
        assert_eq!(list, vec![PathBuf::from("a").join("b"), PathBuf::from("c")]);
    }

    #[test]
    fn a_folder_of_a_pair_is_inside_the_source_and_not_it() {
        let f = Folders::new();
        let source = f.path("src");
        assert!(matches!(
            add_to_pair(&[], None, &f.path("src/a")),
            Err(FilterError::SourceNotChosen)
        ));
        assert!(matches!(
            add_to_pair(&[], Some(&source), &source),
            Err(FilterError::Root)
        ));
        for outside in ["other", ""] {
            assert!(
                matches!(
                    add_to_pair(&[], Some(&source), &f.path(outside)),
                    Err(FilterError::Outside)
                ),
                "{outside}"
            );
        }
    }

    #[test]
    fn a_folder_of_a_pair_follows_the_same_rules() {
        let f = Folders::new();
        let source = f.path("src");
        let list = vec![PathBuf::from("a")];
        assert!(matches!(
            add_to_pair(&list, Some(&source), &f.path("src/a")),
            Err(FilterError::Duplicate)
        ));
        assert!(matches!(
            add_to_pair(&list, Some(&source), &f.path("src/a/b")),
            Err(FilterError::InsideAdded)
        ));
        assert!(matches!(
            add_to_pair(&[], Some(&source), &f.path("src/file.txt")),
            Err(FilterError::NotFolder)
        ));
    }

    #[test]
    fn a_folder_is_removed_whatever_its_spelling() {
        let list = vec![PathBuf::from("a"), PathBuf::from("b")];
        assert_eq!(remove(&list, Path::new("./a/")), vec![PathBuf::from("b")]);
        assert_eq!(remove(&list, Path::new("c")), list);
    }

    #[test]
    fn the_global_folders_inside_a_root_are_found() {
        let global = vec![
            PathBuf::from("/data/docs/cache"),
            PathBuf::from("/data/docs"),
            PathBuf::from("/data/docs-old/cache"),
            PathBuf::from("/other"),
        ];
        assert_eq!(
            global_inside(&global, Path::new("/data/docs")),
            vec![PathBuf::from("/data/docs/cache")]
        );
    }
}
