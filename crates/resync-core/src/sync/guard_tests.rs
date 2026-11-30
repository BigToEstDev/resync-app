//! The guard against a mass deletion on real folders: the threshold, the replaced, the excluded.

use super::tests::{Fixture, id, write};
use super::*;

/// `count` files `name0..` in `folder` of `root`.
fn files(root: &std::path::Path, folder: &str, count: u32) {
    for i in 0..count {
        write(root, &format!("{folder}/f{i}.txt"), "a", 0);
    }
}

#[test]
fn the_destination_emptied_by_an_empty_source_is_a_mass_deletion() {
    let fx = Fixture::new();
    files(&fx.destination, "d", MASS_DELETION_MIN_FILES as u32 + 4);

    let tree = fx.build();
    assert_eq!(mass_deletion(&tree, &Selection::new(&tree)), Some(40));
}

#[test]
fn fewer_files_than_the_least_are_not_one() {
    let fx = Fixture::new();
    files(&fx.destination, "d", MASS_DELETION_MIN_FILES as u32 - 1);

    let tree = fx.build();
    assert_eq!(mass_deletion(&tree, &Selection::new(&tree)), None);
}

#[test]
fn less_than_the_share_of_the_side_is_not_one() {
    let fx = Fixture::new();
    files(&fx.source, "kept", 61);
    files(&fx.destination, "kept", 61);
    files(&fx.destination, "gone", 40);

    let tree = fx.build();
    assert_eq!(mass_deletion(&tree, &Selection::new(&tree)), None);
}

#[test]
fn the_replaced_count_as_the_deleted() {
    let fx = Fixture::new();
    files(&fx.source, "kept", 50);
    files(&fx.destination, "kept", 50);
    files(&fx.destination, "gone", 30);
    // Newer in the source: replaced in the destination
    for i in 0..20 {
        write(&fx.source, &format!("changed/f{i}.txt"), "new", 10);
        write(&fx.destination, &format!("changed/f{i}.txt"), "old", 0);
    }

    let tree = fx.build();
    assert_eq!(mass_deletion(&tree, &Selection::new(&tree)), Some(50));
}

#[test]
fn the_excluded_are_not_counted() {
    let fx = Fixture::new();
    files(&fx.destination, "a", 30);
    files(&fx.destination, "b", 10);

    let tree = fx.build();
    let mut selection = Selection::new(&tree);
    assert!(selection.toggle(&tree, id(&tree, "b")));
    assert_eq!(mass_deletion(&tree, &selection), None);
}
