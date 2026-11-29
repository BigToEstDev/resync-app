//! Building the diff of a pair of folders: both are scanned at once, then matched.

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;

use super::merge::{Way, merge};
use super::scan::{ScanDir, scan};
use super::{Comparer, DiffError, DiffTree, Roots};
use crate::baseline::Baseline;
use crate::cancel::CancelToken;
use crate::filter::{FilterRules, SideFilter};
use crate::profile::{NotReady, SyncDirection, SyncPair, check_ready};

/// Scans the source and the destination of `pair` - each in its own thread - and matches them into the
/// tree of the result. Nothing is scanned unless the pair is ready ([`check_ready`]): every folder chosen
/// and there, none in the global filter `global`. What the filters - `global` and the pair's own -
/// hold is left out: a folder not looked into, a file not read. `scanned` counts the entries read on both sides, for the progress; `cancel` stops both scans.
///
/// Two ways the sides are matched against `baseline` - the last sync of the pair; one of other folders
/// is not used, the sync goes as the first one. One way it is not looked at.
pub fn build(
    pair: &SyncPair,
    global: &FilterRules,
    baseline: Option<&Baseline>,
    comparer: &dyn Comparer,
    cancel: &CancelToken,
    scanned: &AtomicU64,
) -> Result<DiffTree, DiffError> {
    check_ready(pair, &global.folders)?;
    let (Some(source_root), Some(destination_root)) = (&pair.source, &pair.destination) else {
        return Err(NotReady::NotChosen.into());
    };

    // A failed side stops the other: its result would be thrown away
    let failed = AtomicBool::new(false);
    let stop = || cancel.is_cancelled() || failed.load(Ordering::Relaxed);
    let scan_side = |root: &Path| {
        let filter = SideFilter::new(root, global, &pair.filter);
        let result = scan(root, root, &filter, &stop, scanned);
        if result.is_err() {
            failed.store(true, Ordering::Relaxed);
        }
        result
    };

    let (source, destination) = thread::scope(|scope| {
        let source = scope.spawn(|| scan_side(source_root));
        let destination = scan_side(destination_root);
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
    let way = match pair.direction {
        SyncDirection::OneWay => Way::One,
        SyncDirection::TwoWay => Way::Two(
            baseline
                .filter(|baseline| baseline.is_of(&roots))
                .map(|baseline| &baseline.root),
        ),
    };
    Ok(merge(source, Some(destination), comparer, roots, way))
}

/// The error that stopped the scans, not the `Cancelled` of the side it stopped.
fn first_failure(
    source: Result<ScanDir, DiffError>,
    destination: Result<ScanDir, DiffError>,
) -> Result<(ScanDir, ScanDir), DiffError> {
    match (source, destination) {
        (Ok(source), Ok(destination)) => Ok((source, destination)),
        (Err(e), _) | (_, Err(e)) if !matches!(e, DiffError::Cancelled) => Err(e),
        _ => Err(DiffError::Cancelled),
    }
}
