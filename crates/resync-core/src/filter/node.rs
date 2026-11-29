//! A node of a diff into the filter of its pair - «leave it out from now on»: by its path from the root
//! of the pair, as a folder or a file - what it is. The scan is what is true: the disk is not asked again.

use super::{FilterError, FilterRules, PathKind, add_scanned};
use crate::diff::{Action, DiffTree, NodeId, NodeKind, SkipReason};

/// The filter of the pair of `tree` with the node `id` added. Not the root, a link or an entry that could
/// not be read; not one already left out. A node of another kind in the destination - a folder in place
/// of a file and back - gets both rules: it is left alone on both sides.
pub fn add_node(
    rules: &FilterRules,
    tree: &DiffTree,
    id: NodeId,
) -> Result<FilterRules, FilterError> {
    let node = tree.node(id).ok_or(FilterError::Missing)?;
    if id == NodeId::ROOT {
        return Err(FilterError::Root);
    }
    match node.action() {
        Action::Skip(SkipReason::Filtered) => return Err(FilterError::Duplicate),
        Action::Skip(SkipReason::Link | SkipReason::Unreadable { .. }) => {
            return Err(FilterError::NotAddable);
        }
        _ => {}
    }
    let relative = tree.relative_path(id).ok_or(FilterError::Missing)?;

    let mut next = rules.clone();
    let (folder, file) = match (node.kind(), node.kinds_differ()) {
        (NodeKind::Link, _) => return Err(FilterError::NotAddable),
        (_, true) => (true, true),
        (NodeKind::Folder, false) => (true, false),
        (NodeKind::File, false) => (false, true),
    };
    if folder {
        next.folders = add_scanned(&rules.folders, PathKind::Folder, relative.clone())?;
    }
    if file {
        next.files = add_scanned(&rules.files, PathKind::File, relative)?;
    }
    Ok(next)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::AtomicU64;

    use super::*;
    use crate::cancel::CancelToken;
    use crate::diff::{TimeSizeComparer, build};
    use crate::profile::SyncPair;

    /// `source`: `docs/a/notes.txt`, `both.txt`, `kind` (a file); `destination`: `both.txt`,
    /// `cache/old.tmp`, `kind/inner.txt` (a folder).
    fn tree() -> (tempfile::TempDir, DiffTree) {
        let dir = tempfile::tempdir().unwrap();
        let (source, destination) = (dir.path().join("source"), dir.path().join("destination"));
        let write = |root: &Path, relative: &str| {
            let path = root.join(relative);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, relative).unwrap();
        };
        for relative in ["docs/a/notes.txt", "both.txt", "kind"] {
            write(&source, relative);
        }
        for relative in ["both.txt", "cache/old.tmp", "kind/inner.txt"] {
            write(&destination, relative);
        }
        let pair = SyncPair {
            source: Some(source),
            destination: Some(destination),
            ..SyncPair::default()
        };
        let tree = build(
            &pair,
            &FilterRules::default(),
            None,
            &TimeSizeComparer,
            &CancelToken::new(),
            &AtomicU64::new(0),
        )
        .unwrap();
        (dir, tree)
    }

    fn find(tree: &DiffTree, path: &str) -> NodeId {
        let mut id = NodeId::ROOT;
        for name in path.split('/') {
            id = tree
                .children(id, true)
                .unwrap()
                .into_iter()
                .find(|child| child.name() == name)
                .unwrap_or_else(|| panic!("no {path}"))
                .id();
        }
        id
    }

    fn rules(folders: &[&str], files: &[&str]) -> FilterRules {
        let paths = |list: &[&str]| list.iter().map(|p| p.split('/').collect()).collect();
        FilterRules {
            folders: paths(folders),
            files: paths(files),
            ..FilterRules::default()
        }
    }

    #[test]
    fn a_folder_or_a_file_goes_by_its_path_from_the_root() {
        let (_dir, tree) = tree();
        let filter = add_node(&FilterRules::default(), &tree, find(&tree, "docs/a")).unwrap();
        let filter = add_node(&filter, &tree, find(&tree, "both.txt")).unwrap();
        assert_eq!(filter, rules(&["docs/a"], &["both.txt"]));
    }

    #[test]
    fn a_node_only_in_the_destination_is_added_too() {
        let (_dir, tree) = tree();
        let filter = add_node(&FilterRules::default(), &tree, find(&tree, "cache")).unwrap();
        let filter = add_node(&filter, &tree, find(&tree, "cache/old.tmp")).unwrap();
        assert_eq!(filter, rules(&["cache"], &["cache/old.tmp"]));
    }

    #[test]
    fn a_node_of_another_kind_in_the_destination_gets_both_rules() {
        let (_dir, tree) = tree();
        let filter = add_node(&FilterRules::default(), &tree, find(&tree, "kind")).unwrap();
        assert_eq!(filter, rules(&["kind"], &["kind"]));
    }

    #[test]
    fn a_folder_holding_added_ones_takes_their_place() {
        let (_dir, tree) = tree();
        let before = rules(&["docs/a"], &[]);
        let filter = add_node(&before, &tree, find(&tree, "docs")).unwrap();
        assert_eq!(filter, rules(&["docs"], &[]));
    }

    #[test]
    fn the_root_a_missing_node_or_one_already_in_is_refused() {
        let (_dir, tree) = tree();
        let none = FilterRules::default();
        assert!(matches!(
            add_node(&none, &tree, NodeId::ROOT),
            Err(FilterError::Root)
        ));
        assert!(matches!(
            add_node(&none, &tree, NodeId(u32::MAX)),
            Err(FilterError::Missing)
        ));
        let filter = add_node(&none, &tree, find(&tree, "both.txt")).unwrap();
        assert!(matches!(
            add_node(&filter, &tree, find(&tree, "both.txt")),
            Err(FilterError::Duplicate)
        ));
    }

    #[test]
    fn a_filtered_node_is_refused_as_already_in() {
        let dir = tempfile::tempdir().unwrap();
        let (source, destination) = (dir.path().join("s"), dir.path().join("d"));
        fs::create_dir_all(source.join("cache")).unwrap();
        fs::create_dir_all(&destination).unwrap();
        let pair = SyncPair {
            source: Some(source),
            destination: Some(destination),
            filter: rules(&["cache"], &[]),
            ..SyncPair::default()
        };
        let tree = build(
            &pair,
            &FilterRules::default(),
            None,
            &TimeSizeComparer,
            &CancelToken::new(),
            &AtomicU64::new(0),
        )
        .unwrap();
        assert!(matches!(
            add_node(&pair.filter, &tree, find(&tree, "cache")),
            Err(FilterError::Duplicate)
        ));
        assert_eq!(pair.filter.folders, vec![PathBuf::from("cache")]);
    }
}
