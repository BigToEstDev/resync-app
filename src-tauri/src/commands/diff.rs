//! The diff of a profile's folders: build it with progress, read it folder by folder, cancel it.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use resync_core::cancel::CancelToken;
use resync_core::diff::{DiffError, DiffNode, DiffTree, NodeId, TimeSizeComparer, build};
use resync_core::profile::{ProfileId, SyncPair};
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use crate::error::CommandError;
use crate::state::{AppState, blocking, lock};

/// The event of the progress of a build: [`DiffProgress`].
pub const PROGRESS_EVENT: &str = "diff-progress";

/// How often the progress of a build is sent to the UI.
const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct DiffProgress {
    profile_id: ProfileId,
    /// The entries read on both sides so far.
    scanned: u64,
}

/// Scans the profile's folders and keeps their diff, sending [`PROGRESS_EVENT`] meanwhile. Returns the
/// root: what changes in all, and whether there is anything to show. A build started for the profile
/// before is cancelled; `cancelled` when this one is cancelled or replaced.
#[tauri::command]
pub async fn diff_build(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<DiffNode, CommandError> {
    let id = ProfileId::parse(&id).ok_or(CommandError::NotFound)?;
    let profiles = state.profiles.clone();
    let pair = blocking(move || Ok(lock(&profiles).get(id)?.sync)).await?;

    let (run, cancel) = lock(&state.diffs).start(id);
    let diffs = state.diffs.clone();
    blocking(move || {
        let result = build_with_progress(&app, id, &pair, &cancel);
        let mut diffs = lock(&diffs);
        match result {
            Ok(tree) => {
                let root = tree.root().clone();
                if diffs.finish(id, run, tree) {
                    Ok(root)
                } else {
                    Err(CommandError::Cancelled)
                }
            }
            Err(error) => {
                diffs.fail(id, run);
                Err(error.into())
            }
        }
    })
    .await
}

/// The children of a folder of the profile's ready diff, in their order; the unchanged ones only when
/// `with_unchanged`.
#[tauri::command]
pub async fn diff_children(
    state: State<'_, AppState>,
    id: String,
    node: NodeId,
    with_unchanged: bool,
) -> Result<Vec<DiffNode>, CommandError> {
    let id = ProfileId::parse(&id).ok_or(CommandError::NotFound)?;
    let tree = lock(&state.diffs)
        .tree(id)
        .ok_or(CommandError::DiffNotReady)?;
    blocking(move || {
        let children = tree
            .children(node, with_unchanged)
            .ok_or(CommandError::NotFound)?;
        Ok(children.into_iter().cloned().collect())
    })
    .await
}

/// Stops the build of the profile's diff and forgets the diff - also when the folders change.
#[tauri::command]
pub async fn diff_cancel(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    let id = ProfileId::parse(&id).ok_or(CommandError::NotFound)?;
    lock(&state.diffs).discard(id);
    Ok(())
}

/// Builds the diff while another thread reports how far it is, until the build ends.
fn build_with_progress(
    app: &AppHandle,
    profile_id: ProfileId,
    pair: &SyncPair,
    cancel: &CancelToken,
) -> Result<DiffTree, DiffError> {
    let scanned = AtomicU64::new(0);
    let (done, ticks) = mpsc::channel::<()>();

    thread::scope(|scope| {
        let scanned = &scanned;
        // The receiver moves into the reporting thread: it cannot be shared
        scope.spawn(move || {
            // Disconnected - the build has ended, `done` is dropped
            while let Err(RecvTimeoutError::Timeout) = ticks.recv_timeout(PROGRESS_INTERVAL) {
                let progress = DiffProgress {
                    profile_id,
                    scanned: scanned.load(Ordering::Relaxed),
                };
                if let Err(e) = app.emit(PROGRESS_EVENT, progress) {
                    log::warn!("diff: the progress could not be sent: {e}");
                }
            }
        });
        let result = build(pair, &TimeSizeComparer, cancel, scanned);
        drop(done);
        result
    })
}
