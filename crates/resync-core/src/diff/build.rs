//! Building the diff of a pair of folders: both are scanned at once, then matched.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;

use super::merge::merge;
use super::scan::{ScanDir, scan};
use super::{Comparer, DiffError, DiffTree, Roots};
use crate::cancel::CancelToken;
use crate::profile::SyncPair;

/// Scans the source and the destination of `pair` - each in its own thread - and matches them into the
/// tree of the result. A destination that does not exist yet is empty. `scanned` counts the entries read
/// on both sides, for the progress; `cancel` stops both scans.
pub fn build(
    pair: &SyncPair,
    comparer: &dyn Comparer,
    cancel: &CancelToken,
    scanned: &AtomicU64,
) -> Result<DiffTree, DiffError> {
    let (Some(source_root), Some(destination_root)) = (&pair.source, &pair.destination) else {
        return Err(DiffError::NotChosen);
    };
    pair.validate()?;
    let (source, destination) = (source_root.as_path(), destination_root.as_path());
    check_source(source)?;
    let destination_exists = check_destination(destination)?;

    // A failed side stops the other: its result would be thrown away
    let failed = AtomicBool::new(false);
    let stop = || cancel.is_cancelled() || failed.load(Ordering::Relaxed);
    let scan_side = |root: &Path| {
        let result = scan(root, &stop, scanned);
        if result.is_err() {
            failed.store(true, Ordering::Relaxed);
        }
        result
    };

    let (source, destination) = thread::scope(|scope| {
        let source = scope.spawn(|| scan_side(source));
        let destination = destination_exists
            .then(|| scan_side(destination))
            .transpose();
        let source = source
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic));
        (source, destination)
    });

    if cancel.is_cancelled() {
        return Err(DiffError::Cancelled);
    }
    let (source, destination) = first_failure(source, destination)?;
    let roots = Roots {
        source: source_root.clone(),
        destination: destination_root.clone(),
    };
    Ok(merge(source, destination, comparer, roots))
}

fn check_source(path: &Path) -> Result<(), DiffError> {
    match fs::metadata(path) {
        Ok(metadata) if metadata.is_dir() => Ok(()),
        Ok(_) => Err(DiffError::SourceNotFolder),
        Err(e) if e.kind() == ErrorKind::NotFound => Err(DiffError::SourceMissing),
        Err(source) => Err(DiffError::Unreadable {
            path: path.to_path_buf(),
            source,
        }),
    }
}

/// Whether the destination is there: it may not be created yet, but it may not be a file.
fn check_destination(path: &Path) -> Result<bool, DiffError> {
    match fs::metadata(path) {
        Ok(metadata) if metadata.is_dir() => Ok(true),
        Ok(_) => Err(DiffError::DestinationNotFolder),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(source) => Err(DiffError::Unreadable {
            path: path.to_path_buf(),
            source,
        }),
    }
}

/// The error that stopped the scans, not the `Cancelled` of the side it stopped.
fn first_failure(
    source: Result<ScanDir, DiffError>,
    destination: Result<Option<ScanDir>, DiffError>,
) -> Result<(ScanDir, Option<ScanDir>), DiffError> {
    match (source, destination) {
        (Ok(source), Ok(destination)) => Ok((source, destination)),
        (Err(e), _) | (_, Err(e)) if !matches!(e, DiffError::Cancelled) => Err(e),
        _ => Err(DiffError::Cancelled),
    }
}
