//! Adding a folder or a file to a filter: it is there and is of its kind, not in the list yet. A folder
//! is not inside a folder of the list either; the folders of the list inside it go - it holds them now.

use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

use super::FilterError;
use crate::fs_name::{Relation, path_key, relation};

/// What a path of a filter is: its list and the checks when it is added.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathKind {
    Folder,
    File,
}

/// The global list of `kind` with `path` (an absolute path) added.
pub fn add_global(
    list: &[PathBuf],
    kind: PathKind,
    path: &Path,
) -> Result<Vec<PathBuf>, FilterError> {
    existing(kind, path)?;
    insert(list, kind, path.to_path_buf())
}

/// The list of `kind` of a pair with `path` added - inside `source`, kept as its path from there.
pub fn add_to_pair(
    list: &[PathBuf],
    kind: PathKind,
    source: Option<&Path>,
    path: &Path,
) -> Result<Vec<PathBuf>, FilterError> {
    let source = source.ok_or(FilterError::SourceNotChosen)?;
    let root = path_key(source);
    match relation(&path_key(path), &root) {
        Relation::Same => return Err(FilterError::Root),
        Relation::Inside => {}
        Relation::Holds | Relation::Apart => return Err(FilterError::Outside),
    }
    existing(kind, path)?;
    // The names as the path is spelled, not as the keys are
    let relative = path
        .components()
        .filter(|c| !matches!(c, Component::CurDir))
        .skip(root.len())
        .collect();
    insert(list, kind, relative)
}

/// The list of `kind` of a pair with `relative` - a path from its root, taken from a scan - added: the
/// rules of the list only, the disk is not asked.
pub fn add_scanned(
    list: &[PathBuf],
    kind: PathKind,
    relative: PathBuf,
) -> Result<Vec<PathBuf>, FilterError> {
    if relative.as_os_str().is_empty() {
        return Err(FilterError::Root);
    }
    insert(list, kind, relative)
}

/// The list without `path` - as it is there, or spelled another way.
pub fn remove(list: &[PathBuf], path: &Path) -> Vec<PathBuf> {
    let key = path_key(path);
    list.iter()
        .filter(|added| path_key(added) != key)
        .cloned()
        .collect()
}

/// The paths of a global list inside `root` - what of it the pair of `root` has.
pub fn global_inside(global: &[PathBuf], root: &Path) -> Vec<PathBuf> {
    let root = path_key(root);
    global
        .iter()
        .filter(|path| relation(&path_key(path), &root) == Relation::Inside)
        .cloned()
        .collect()
}

/// Files are not inside one another: for them only the same one is refused.
fn insert(list: &[PathBuf], kind: PathKind, path: PathBuf) -> Result<Vec<PathBuf>, FilterError> {
    let key = path_key(&path);
    let mut next = Vec::with_capacity(list.len() + 1);
    for added in list {
        match (relation(&key, &path_key(added)), kind) {
            (Relation::Same, _) => return Err(FilterError::Duplicate),
            (Relation::Inside, PathKind::Folder) => return Err(FilterError::InsideAdded),
            (Relation::Holds, PathKind::Folder) => {}
            _ => next.push(added.clone()),
        }
    }
    next.push(path);
    Ok(next)
}

fn existing(kind: PathKind, path: &Path) -> Result<(), FilterError> {
    match (fs::metadata(path), kind) {
        (Ok(metadata), PathKind::Folder) if metadata.is_dir() => Ok(()),
        (Ok(metadata), PathKind::File) if metadata.is_file() => Ok(()),
        (Ok(_), PathKind::Folder) => Err(FilterError::NotFolder),
        (Ok(_), PathKind::File) => Err(FilterError::NotFile),
        (Err(e), _) if e.kind() == ErrorKind::NotFound => Err(FilterError::Missing),
        (Err(source), _) => Err(FilterError::Unreadable {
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
        let list = add_global(&[], PathKind::Folder, &f.path("src/a")).unwrap();
        let list = add_global(&list, PathKind::Folder, &f.path("other")).unwrap();
        assert_eq!(list, vec![f.path("src/a"), f.path("other")]);
    }

    #[test]
    fn only_an_existing_folder_is_added() {
        let f = Folders::new();
        assert!(matches!(
            add_global(&[], PathKind::Folder, &f.path("gone")),
            Err(FilterError::Missing)
        ));
        assert!(matches!(
            add_global(&[], PathKind::Folder, &f.path("src/file.txt")),
            Err(FilterError::NotFolder)
        ));
    }

    #[test]
    fn a_folder_already_there_or_inside_one_is_refused() {
        let f = Folders::new();
        let list = vec![f.path("src/a")];
        assert!(matches!(
            add_global(&list, PathKind::Folder, &f.path("src/./a/")),
            Err(FilterError::Duplicate)
        ));
        assert!(matches!(
            add_global(&list, PathKind::Folder, &f.path("src/a/b")),
            Err(FilterError::InsideAdded)
        ));
    }

    #[test]
    fn a_folder_holding_added_ones_takes_their_place() {
        let f = Folders::new();
        let list = vec![f.path("src/a/b"), f.path("other"), f.path("src/c")];
        let list = add_global(&list, PathKind::Folder, &f.path("src")).unwrap();
        assert_eq!(list, vec![f.path("other"), f.path("src")]);
    }

    #[test]
    fn a_folder_of_a_pair_is_kept_from_the_source() {
        let f = Folders::new();
        let source = f.path("src");
        let list = add_to_pair(&[], PathKind::Folder, Some(&source), &f.path("src/a/b")).unwrap();
        assert_eq!(list, vec![PathBuf::from("a").join("b")]);
        let list = add_to_pair(&list, PathKind::Folder, Some(&source), &f.path("src/c")).unwrap();
        assert_eq!(list, vec![PathBuf::from("a").join("b"), PathBuf::from("c")]);
    }

    #[test]
    fn a_folder_of_a_pair_is_inside_the_source_and_not_it() {
        let f = Folders::new();
        let source = f.path("src");
        assert!(matches!(
            add_to_pair(&[], PathKind::Folder, None, &f.path("src/a")),
            Err(FilterError::SourceNotChosen)
        ));
        assert!(matches!(
            add_to_pair(&[], PathKind::Folder, Some(&source), &source),
            Err(FilterError::Root)
        ));
        for outside in ["other", ""] {
            assert!(
                matches!(
                    add_to_pair(&[], PathKind::Folder, Some(&source), &f.path(outside)),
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
            add_to_pair(&list, PathKind::Folder, Some(&source), &f.path("src/a")),
            Err(FilterError::Duplicate)
        ));
        assert!(matches!(
            add_to_pair(&list, PathKind::Folder, Some(&source), &f.path("src/a/b")),
            Err(FilterError::InsideAdded)
        ));
        assert!(matches!(
            add_to_pair(
                &[],
                PathKind::Folder,
                Some(&source),
                &f.path("src/file.txt")
            ),
            Err(FilterError::NotFolder)
        ));
    }

    #[test]
    fn a_file_is_added_globally_and_to_a_pair() {
        let f = Folders::new();
        let file = f.path("src/file.txt");
        assert_eq!(
            add_global(&[], PathKind::File, &file).unwrap(),
            vec![file.clone()]
        );
        assert_eq!(
            add_to_pair(&[], PathKind::File, Some(&f.path("src")), &file).unwrap(),
            vec![PathBuf::from("file.txt")]
        );
    }

    #[test]
    fn only_an_existing_file_not_added_yet_is_added() {
        let f = Folders::new();
        assert!(matches!(
            add_global(&[], PathKind::File, &f.path("src/gone.txt")),
            Err(FilterError::Missing)
        ));
        assert!(matches!(
            add_global(&[], PathKind::File, &f.path("src/c")),
            Err(FilterError::NotFile)
        ));
        let list = vec![f.path("src/file.txt")];
        assert!(matches!(
            add_global(&list, PathKind::File, &f.path("src/./file.txt")),
            Err(FilterError::Duplicate)
        ));
        assert!(matches!(
            add_to_pair(
                &[],
                PathKind::File,
                Some(&f.path("other")),
                &f.path("src/file.txt")
            ),
            Err(FilterError::Outside)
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
