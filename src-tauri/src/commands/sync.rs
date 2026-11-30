//! The sync of a profile's diff: run it with progress, cancel it.

use resync_core::baseline::Baseline;
use resync_core::profile::{ProfileId, SyncDirection, check_ready};
use resync_core::sync::{
    DeletionMode, Disposer, PermanentDisposer, ProgressSnapshot, SyncProgress, SyncReport,
    SystemBin, TrashDisposer, VersionsDisposer, local_now, sync_with,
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

/// The files the sync of the diff `run` deletes or replaces, when they are much of a side and the settings
/// warn of it - asked about before `sync_run`; `null` - nothing to ask. Nothing is done, the diff stays.
#[tauri::command]
pub async fn sync_check(
    state: State<'_, AppState>,
    id: String,
    run: RunId,
) -> Result<Option<u64>, CommandError> {
    let id = ProfileId::parse(&id).ok_or(CommandError::NotFound)?;
    let settings = state.settings.clone();
    let warn = blocking(move || Ok(lock(&settings).load().mass_deletion_warning)).await?;
    if !warn {
        return Ok(None);
    }
    mass_deletion_of(&state, id, run).await
}

/// The mass deletion of the ready diff `run` ([`crate::diffs::Diffs::mass_deletion`]).
async fn mass_deletion_of(
    state: &AppState,
    id: ProfileId,
    run: RunId,
) -> Result<Option<u64>, CommandError> {
    let diffs = state.diffs.clone();
    blocking(move || Ok(lock(&diffs).mass_deletion(id, run)?)).await
}

/// Syncs the included part of the profile's diff `run`, sending [`PROGRESS_EVENT`] meanwhile; the
/// deleted and the replaced go as the profile says - for good, to the trash, to its versions folder named
/// as the settings say. Not unless every folder of the profile is there - nothing is created. The diff is forgotten after it - also when it fails: the folders changed.
/// Two ways the baseline is written after it - what was done, the rest as it was.
/// `diffStale` - the profile's folders or direction are no longer the ones of the diff; `diffOutdated` -
/// the folders changed since the diff, nothing is done; `massDeletion` - the sync deletes or replaces much of
/// a side and the settings warn of it: nothing is done unless `massDeletionConfirmed`.
#[tauri::command]
pub async fn sync_run(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    run: RunId,
    mass_deletion_confirmed: bool,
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
    let warn_mass_deletion = settings.mass_deletion_warning && !mass_deletion_confirmed;
    let disposer: Box<dyn Disposer> = match (pair.deletion, pair.versions.clone()) {
        (DeletionMode::Permanent, _) => Box::new(PermanentDisposer),
        (DeletionMode::Trash, _) => Box::new(TrashDisposer::new(SystemBin)),
        (DeletionMode::Versioning, Some(versions)) => {
            Box::new(VersionsDisposer::new(versions, naming, local_now()))
        }
        // The check above refuses it
        (DeletionMode::Versioning, None) => return Err(CommandError::VersionsNotChosen),
    };

    // The UI asks first (`sync_check`); this one keeps it so even when it did not
    if warn_mass_deletion && let Some(count) = mass_deletion_of(&state, id, run).await? {
        return Err(CommandError::MassDeletion { count });
    }

    let job = lock(&state.diffs).begin_sync(id, run)?;
    let roots = job.tree.roots();
    if pair.source.as_ref() != Some(&roots.source)
        || pair.destination.as_ref() != Some(&roots.destination)
        || pair.direction != job.tree.direction()
    {
        lock(&state.diffs).end_sync(id, run);
        return Err(CommandError::DiffStale);
    }

    let diffs = state.diffs.clone();
    let baselines = state.baselines.clone();
    blocking(move || {
        let two_way = pair.direction == SyncDirection::TwoWay;
        let old = baselines.for_pair(id, &pair);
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
            sync_with(
                &job.tree,
                &job.selection,
                disposer.as_ref(),
                &job.cancel,
                &progress,
            )
        });
        let synced = match result {
            Ok(synced) => synced,
            Err(error) => {
                lock(&diffs).end_sync(id, run);
                return Err(error.into());
            }
        };
        // Before the profile is free again: the next diff is built with it
        if two_way {
            let baseline =
                Baseline::after(&job.tree, old.as_ref(), |node| synced.done.contains(node));
            // Not written, the old one stays: what was done is alike on both sides, the next diff
            // finds nothing to do of it
            if let Err(e) = baselines.save(id, &baseline) {
                log::error!("sync: the baseline of {id} is not written: {e}");
            }
        }
        lock(&diffs).end_sync(id, run);
        for failure in &synced.report.failures {
            log::debug!("sync: {} failed: {:?}", failure.path, failure.reason);
        }
        Ok(synced.report)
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
