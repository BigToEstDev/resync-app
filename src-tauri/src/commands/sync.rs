//! The sync of a profile's diff: run it with progress, cancel it.

use resync_core::profile::{ProfileId, check_ready};
use resync_core::sync::{
    DeletionMode, Disposer, PermanentDisposer, ProgressSnapshot, SyncProgress, SyncReport,
    SystemBin, TrashDisposer, VersionsDisposer, local_now, sync,
};
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use crate::diffs::RunId;
use crate::error::CommandError;
use crate::progress::while_reporting;
use crate::state::{AppState, blocking, lock};

/// The event of the progress of a sync: [`SyncProgressEvent`].
pub const PROGRESS_EVENT: &str = "sync-progress";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct SyncProgressEvent {
    profile_id: ProfileId,
    #[serde(flatten)]
    progress: ProgressSnapshot,
}

/// Syncs the included part of the profile's diff `run`, sending [`PROGRESS_EVENT`] meanwhile; the
/// deleted and the replaced go as the profile says - for good, to the trash, to its versions folder named
/// as the settings say. Not unless every folder of the profile is there - nothing is created. The diff is forgotten after it - also when it fails: the folders changed.
/// `diffStale` - the profile's folders are no longer the ones of the diff; `diffOutdated` - the folders
/// changed since the diff, nothing is done.
#[tauri::command]
pub async fn sync_run(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    run: RunId,
) -> Result<SyncReport, CommandError> {
    let id = ProfileId::parse(&id).ok_or(CommandError::NotFound)?;
    let presets = state.presets.clone();
    let pair = blocking(move || Ok(lock(&presets).profiles().get(id)?.sync)).await?;
    // Every folder of the profile there - nothing is created in place of one gone
    let settings = state.settings.clone();
    let settings = blocking(move || Ok(lock(&settings).load())).await?;
    let ready = pair.clone();
    let global = settings.filter.folders;
    blocking(move || Ok(check_ready(&ready, &global)?)).await?;
    let naming = settings.version_naming;
    let disposer: Box<dyn Disposer> = match (pair.deletion, pair.versions.clone()) {
        (DeletionMode::Permanent, _) => Box::new(PermanentDisposer),
        (DeletionMode::Trash, _) => Box::new(TrashDisposer::new(SystemBin)),
        (DeletionMode::Versioning, Some(versions)) => {
            Box::new(VersionsDisposer::new(versions, naming, local_now()))
        }
        // The check above refuses it
        (DeletionMode::Versioning, None) => return Err(CommandError::VersionsNotChosen),
    };

    let job = lock(&state.diffs).begin_sync(id, run)?;
    let roots = job.tree.roots();
    if pair.source.as_ref() != Some(&roots.source)
        || pair.destination.as_ref() != Some(&roots.destination)
    {
        lock(&state.diffs).end_sync(id, run);
        return Err(CommandError::DiffStale);
    }

    let diffs = state.diffs.clone();
    blocking(move || {
        let progress = SyncProgress::default();
        let report = || {
            let event = SyncProgressEvent {
                profile_id: id,
                progress: progress.snapshot(),
            };
            if let Err(e) = app.emit(PROGRESS_EVENT, event) {
                log::warn!("sync: the progress could not be sent: {e}");
            }
        };
        let result = while_reporting(report, || {
            sync(
                &job.tree,
                &job.selection,
                disposer.as_ref(),
                &job.cancel,
                &progress,
            )
        });
        lock(&diffs).end_sync(id, run);
        if let Ok(done) = &result {
            for failure in &done.failures {
                log::debug!("sync: {} failed: {:?}", failure.path, failure.reason);
            }
        }
        Ok(result?)
    })
    .await
}

/// Stops the profile's sync before its next step - a file being copied is not left half-written.
#[tauri::command]
pub async fn sync_cancel(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    let id = ProfileId::parse(&id).ok_or(CommandError::NotFound)?;
    lock(&state.diffs).cancel_sync(id);
    Ok(())
}
