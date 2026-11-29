//! The diff of a profile's folders: build it with progress, read it folder by folder, uncheck what is
//! not to be synced, cancel it.

use std::sync::atomic::{AtomicU64, Ordering};

use resync_core::cancel::CancelToken;
use resync_core::diff::{NodeId, Side, TimeSizeComparer, build};
use resync_core::profile::ProfileId;
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use crate::commands::filter::global_filter;
use crate::diffs::{DiffReady, NodeView, Resolved, RunId, Toggled};
use crate::error::CommandError;
use crate::progress::while_reporting;
use crate::state::{AppState, blocking, lock};

/// The event of the progress of a build: [`DiffProgress`].
pub const PROGRESS_EVENT: &str = "diff-progress";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct DiffProgress {
    profile_id: ProfileId,
    /// The entries read on both sides so far.
    scanned: u64,
}

/// Scans the profile's folders - not the folders of the filters - and keeps their diff, sending [`PROGRESS_EVENT`] meanwhile. A build
/// started for the profile before is cancelled; `cancelled` when this one is cancelled or replaced.
#[tauri::command]
pub async fn diff_build(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<DiffReady, CommandError> {
    let id = ProfileId::parse(&id).ok_or(CommandError::NotFound)?;
    let presets = state.presets.clone();
    let pair = blocking(move || Ok(lock(&presets).profiles().get(id)?.sync)).await?;
    let global = global_filter(&state).await?;

    let (run, cancel) = lock(&state.diffs).start(id)?;
    let diffs = state.diffs.clone();
    let baselines = state.baselines.clone();
    blocking(move || {
        let baseline = baselines.for_pair(id, &pair);
        let scanned = AtomicU64::new(0);
        let report = || {
            let progress = DiffProgress {
                profile_id: id,
                scanned: scanned.load(Ordering::Relaxed),
            };
            if let Err(e) = app.emit(PROGRESS_EVENT, progress) {
                log::warn!("diff: the progress could not be sent: {e}");
            }
        };
        let result = while_reporting(report, || {
            build(
                &pair,
                &global,
                baseline.as_ref(),
                &TimeSizeComparer,
                &cancel,
                &scanned,
            )
        });

        let mut diffs = lock(&diffs);
        match result {
            Ok(tree) => diffs.finish(id, run, tree).ok_or(CommandError::Cancelled),
            Err(error) => {
                diffs.fail(id, run);
                Err(error.into())
            }
        }
    })
    .await
}

/// The profile's ready diff, kept since it was built - when the UI shows the profile again; `null` when
/// there is none or it is still being built.
#[tauri::command]
pub async fn diff_get(
    state: State<'_, AppState>,
    id: String,
) -> Result<Option<DiffReady>, CommandError> {
    let id = ProfileId::parse(&id).ok_or(CommandError::NotFound)?;
    let diffs = state.diffs.clone();
    blocking(move || Ok(lock(&diffs).ready(id))).await
}

/// The children of a folder of the profile's ready diff, in their order, with their checkboxes; the
/// unchanged ones only when `with_unchanged`.
#[tauri::command]
pub async fn diff_children(
    state: State<'_, AppState>,
    id: String,
    node: NodeId,
    with_unchanged: bool,
) -> Result<Vec<NodeView>, CommandError> {
    let id = ProfileId::parse(&id).ok_or(CommandError::NotFound)?;
    let diffs = state.diffs.clone();
    blocking(move || Ok(lock(&diffs).children(id, node, with_unchanged)?)).await
}

/// Checks or unchecks a node of the diff `run` - with all it holds.
#[tauri::command]
pub async fn diff_toggle(
    state: State<'_, AppState>,
    id: String,
    run: RunId,
    node: NodeId,
) -> Result<Toggled, CommandError> {
    let id = ProfileId::parse(&id).ok_or(CommandError::NotFound)?;
    let diffs = state.diffs.clone();
    blocking(move || Ok(lock(&diffs).toggle(id, run, node)?)).await
}

/// Chooses the version of a conflict of the diff `run`: `winner` - the side kept, `null` - back to the
/// conflict. A folder chosen over a file is read first - its content is added to the other side.
#[tauri::command]
pub async fn diff_resolve(
    state: State<'_, AppState>,
    id: String,
    run: RunId,
    node: NodeId,
    winner: Option<Side>,
) -> Result<Resolved, CommandError> {
    let id = ProfileId::parse(&id).ok_or(CommandError::NotFound)?;
    let tree = lock(&state.diffs).tree(id, run)?;
    let to_scan = winner.filter(|side| tree.folder_to_scan(node, *side).is_some());
    let folder = match to_scan {
        Some(side) => {
            let global = global_filter(&state).await?;
            let presets = state.presets.clone();
            let folder = blocking(move || {
                let own = lock(&presets).profiles().get(id)?.sync.filter;
                Ok(tree.scan_folder(node, side, &global, &own, &CancelToken::new())?)
            })
            .await?;
            Some(folder)
        }
        // The tree is not held while it changes: it is not copied then
        None => {
            drop(tree);
            None
        }
    };
    let diffs = state.diffs.clone();
    blocking(move || Ok(lock(&diffs).resolve(id, run, node, winner, folder)?)).await
}

/// Stops the build of the profile's diff and forgets the diff - also when the folders change.
#[tauri::command]
pub async fn diff_cancel(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    let id = ProfileId::parse(&id).ok_or(CommandError::NotFound)?;
    lock(&state.diffs).discard(id);
    Ok(())
}
