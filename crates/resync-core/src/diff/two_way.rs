//! The rules of the two-way diff: each side against the baseline of the last sync. Changed on one side -
//! copied to the other; deleted on one side as it was on the other - deleted there too; changed on one
//! side, deleted on the other - the changed one is kept; changed on both - a conflict, the user chooses.
//! Without a baseline - the first sync - what is on one side is copied, nothing is deleted.

use super::merge::{Entry, Shape, on_side};
use super::{Action, Comparer, ConflictKind, Side};
use crate::baseline::{BaseDir, BaseEntry};

/// What became of an entry of a side since the last sync.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Change {
    /// Not there, and it was not.
    Absent,
    New,
    Unchanged,
    Changed,
    Gone,
}

fn change(
    comparer: &dyn Comparer,
    side: Side,
    now: Option<&Entry>,
    base: Option<&BaseEntry>,
) -> Change {
    match (now, base) {
        (None, None) => Change::Absent,
        (None, Some(_)) => Change::Gone,
        (Some(_), None) => Change::New,
        (Some(Entry::File(now)), Some(BaseEntry::File(was))) => {
            if comparer.is_same(now, &was.on(side)) {
                Change::Unchanged
            } else {
                Change::Changed
            }
        }
        // Its content is matched below
        (Some(Entry::Dir(_)), Some(BaseEntry::Folder(_))) => Change::Unchanged,
        // A file in place of a folder and back
        (Some(_), Some(_)) => Change::Changed,
    }
}

/// The node of an entry of the source and the destination - one of them at least; `base` - as the last
/// sync left it.
pub(super) fn shape<'b>(
    comparer: &dyn Comparer,
    source: Option<Entry>,
    destination: Option<Entry>,
    base: Option<&'b BaseEntry>,
) -> Shape<'b> {
    let base_dir = match base {
        Some(BaseEntry::Folder(dir)) => Some(dir),
        Some(BaseEntry::File(_)) | None => None,
    };
    let in_source = change(comparer, Side::Source, source.as_ref(), base);
    let in_destination = change(comparer, Side::Destination, destination.as_ref(), base);

    match (source, destination) {
        (Some(s), Some(d)) => on_both(comparer, s, d, in_source, in_destination, base_dir),
        (Some(s), None) => on_one(Side::Source, s, in_source, in_destination, base_dir),
        (None, Some(d)) => on_one(Side::Destination, d, in_destination, in_source, base_dir),
        (None, None) => unreachable!("an entry is on one side at least"),
    }
}

/// On `side` only; `there` - what became of it on the other side.
fn on_one<'b>(
    side: Side,
    entry: Entry,
    here: Change,
    there: Change,
    base: Option<&'b BaseDir>,
) -> Shape<'b> {
    if there == Change::Gone && here == Change::Unchanged {
        // Deleted there as it is here: deleted here - a folder unless something inside is to be kept
        let mut shape = Shape::of(side, entry, Action::Delete { side }, base);
        if shape.below.is_some() {
            shape.restore = Some(side.other());
        }
        return shape;
    }
    // Created here, or changed here and deleted there: copied there. The baseline says nothing of what
    // is inside - it was a file, or there was none
    Shape::of(side, entry, Action::Add { side: side.other() }, None)
}

fn on_both<'b>(
    comparer: &dyn Comparer,
    source: Entry,
    destination: Entry,
    in_source: Change,
    in_destination: Change,
    base: Option<&'b BaseDir>,
) -> Shape<'b> {
    match (source, destination) {
        (Entry::Dir(s), Entry::Dir(d)) => {
            Shape::folder(Action::Unchanged).below(Some(s), Some(d), base)
        }
        // Alike, however they came to be
        (Entry::File(s), Entry::File(d)) if comparer.is_same(&s, &d) => {
            Shape::file(Action::Unchanged, Some(s), Some(d))
        }
        (s, d) => match (in_source, in_destination) {
            (Change::Unchanged, Change::Changed) => replace(Side::Source, s, d),
            (Change::Changed, Change::Unchanged) => replace(Side::Destination, s, d),
            (Change::New, Change::New) => conflict(ConflictKind::BothNew, &s, &d),
            // Both changed - or the baseline is not what the sides were: neither is trusted
            _ => conflict(ConflictKind::BothChanged, &s, &d),
        },
    }
}

/// The entry on `side` is replaced by the other side's.
fn replace<'b>(side: Side, source: Entry, destination: Entry) -> Shape<'b> {
    let action = Action::Update { side };
    let (source_meta, destination_meta) = (source.meta(), destination.meta());
    let winner = side.other();
    let winning = match winner {
        Side::Source => source,
        Side::Destination => destination,
    };
    match winning {
        Entry::File(_) => Shape::file(action, source_meta, destination_meta),
        // A folder in place of a file: all its content is new there
        Entry::Dir(dir) => {
            let (below_source, below_destination) = on_side(winner, dir);
            Shape {
                source: source_meta,
                destination: destination_meta,
                ..Shape::folder(action)
            }
            .below(below_source, below_destination, None)
        }
    }
}

/// Two files - a file; a file and a folder - a folder with the file's meta, its content not shown until a
/// side is chosen.
fn conflict<'b>(kind: ConflictKind, source: &Entry, destination: &Entry) -> Shape<'b> {
    let action = Action::Conflict { kind };
    let (source_meta, destination_meta) = (source.meta(), destination.meta());
    match (source, destination) {
        (Entry::File(_), Entry::File(_)) => Shape::file(action, source_meta, destination_meta),
        _ => Shape {
            source: source_meta,
            destination: destination_meta,
            ..Shape::folder(action)
        },
    }
}
