//! The guard against a mass deletion: a sync that would take away much of a side - a wrong disk plugged
//! in, a folder emptied or replaced - waits for the user to confirm it.

use super::Selection;
use crate::diff::{Action, DiffTree, Side};

/// The fewest files lost on a side that make a mass deletion.
pub const MASS_DELETION_MIN_FILES: u64 = 36;
/// The least share of the files of a side, in percent, lost on it that makes a mass deletion.
pub const MASS_DELETION_MIN_PERCENT: u64 = 50;

/// The files of one side: all of them, and those the sync deletes or replaces.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct SideFiles {
    total: u64,
    lost: u64,
}

impl SideFiles {
    fn is_mass(self) -> bool {
        self.lost >= MASS_DELETION_MIN_FILES
            && self.lost * 100 >= self.total * MASS_DELETION_MIN_PERCENT
    }
}

/// The files the included part of a diff deletes or replaces, on both sides - when on either side they
/// are a mass deletion; `None` - they are not.
pub fn mass_deletion(tree: &DiffTree, selection: &Selection) -> Option<u64> {
    let mut source = SideFiles::default();
    let mut destination = SideFiles::default();
    for node in tree.nodes() {
        for side in [Side::Source, Side::Destination] {
            // A file there - a folder or a link has no meta
            if node.meta(side).is_none() {
                continue;
            }
            let files = match side {
                Side::Source => &mut source,
                Side::Destination => &mut destination,
            };
            files.total += 1;
            let loses = matches!(
                node.action,
                Action::Delete { side: done } | Action::Update { side: done } if done == side
            );
            if loses && selection.is_included(tree, node.id()) {
                files.lost += 1;
            }
        }
    }
    (source.is_mass() || destination.is_mass()).then_some(source.lost + destination.lost)
}
