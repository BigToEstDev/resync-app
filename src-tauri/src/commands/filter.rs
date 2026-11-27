//! The folders not synced: the global filter of the settings and the filter of a profile, folder by
//! folder; what of the global one a profile has.

use std::path::PathBuf;

use resync_core::filter::{
    FilterError, FilterRules, PathKind, add_global, add_to_pair, check_pair, global_inside, remove,
};
use resync_core::profile::{Profile, ProfileId};
use tauri::State;

use crate::commands::profiles::parse_profile;
use crate::error::CommandError;
use crate::state::{AppState, blocking, lock};

/// The global filter.
#[tauri::command]
pub async fn settings_filter_get(state: State<'_, AppState>) -> Result<Vec<PathBuf>, CommandError> {
    Ok(global_filter(&state).await?.folders)
}

/// Adds `folder` to the global filter - see `add_global` for the refusals - and returns the filter as
/// saved. What is scanned changes for every profile: not while one is synced, every diff is forgotten.
#[tauri::command]
pub async fn settings_filter_add(
    state: State<'_, AppState>,
    folder: PathBuf,
) -> Result<Vec<PathBuf>, CommandError> {
    change_global(&state, move |filter| {
        add_global(filter, PathKind::Folder, &folder)
    })
    .await
}

/// Takes `folder` out of the global filter; as at `settings_filter_add`.
#[tauri::command]
pub async fn settings_filter_remove(
    state: State<'_, AppState>,
    folder: PathBuf,
) -> Result<Vec<PathBuf>, CommandError> {
    change_global(&state, move |filter| Ok(remove(filter, &folder))).await
}

/// Adds `folder` - inside the source - to the profile's filter, kept as its path from the source; see
/// `add_to_pair` for the refusals. Not while the profile is synced; its diff is forgotten.
#[tauri::command]
pub async fn profile_filter_add(
    state: State<'_, AppState>,
    id: String,
    folder: PathBuf,
) -> Result<Profile, CommandError> {
    let id = parse_profile(&id)?;
    change_own(&state, id, move |filter, source| {
        add_to_pair(filter, PathKind::Folder, source, &folder)
    })
    .await
}

/// Takes `folder` - as the filter has it - out of the profile's filter; as at `profile_filter_add`.
#[tauri::command]
pub async fn profile_filter_remove(
    state: State<'_, AppState>,
    id: String,
    folder: PathBuf,
) -> Result<Profile, CommandError> {
    let id = parse_profile(&id)?;
    change_own(&state, id, move |filter, _| Ok(remove(filter, &folder))).await
}

/// `sourceFiltered` / `destinationFiltered` when a folder of the profile is in the global filter.
#[tauri::command]
pub async fn profile_filter_check(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), CommandError> {
    let id = parse_profile(&id)?;
    let global = global_filter(&state).await?;
    let presets = state.presets.clone();
    blocking(move || {
        let sync = lock(&presets).profiles().get(id)?.sync;
        Ok(check_pair(&sync, &global.folders)?)
    })
    .await
}

/// The folders of the global filter inside the profile's source or destination.
#[tauri::command]
pub async fn profile_filter_global(
    state: State<'_, AppState>,
    id: String,
) -> Result<Vec<PathBuf>, CommandError> {
    let id = parse_profile(&id)?;
    let global = global_filter(&state).await?;
    let presets = state.presets.clone();
    blocking(move || {
        let sync = lock(&presets).profiles().get(id)?.sync;
        Ok([sync.source, sync.destination]
            .iter()
            .flatten()
            .flat_map(|root| global_inside(&global.folders, root))
            .collect())
    })
    .await
}

pub async fn global_filter(state: &AppState) -> Result<FilterRules, CommandError> {
    let settings = state.settings.clone();
    blocking(move || Ok(lock(&settings).load().filter)).await
}

async fn change_global(
    state: &AppState,
    change: impl FnOnce(&[PathBuf]) -> Result<Vec<PathBuf>, FilterError> + Send + 'static,
) -> Result<Vec<PathBuf>, CommandError> {
    lock(&state.diffs).none_syncing()?;
    let store = state.settings.clone();
    let filter = blocking(move || {
        let store = lock(&store);
        let mut settings = store.load();
        settings.filter.folders = change(&settings.filter.folders)?;
        store
            .save(&settings)
            .map_err(|e| CommandError::unexpected("settings", e))?;
        Ok(settings.filter.folders)
    })
    .await?;
    lock(&state.diffs).discard_all();
    Ok(filter)
}

async fn change_own(
    state: &AppState,
    id: ProfileId,
    change: impl FnOnce(&[PathBuf], Option<&std::path::Path>) -> Result<Vec<PathBuf>, FilterError>
    + Send
    + 'static,
) -> Result<Profile, CommandError> {
    lock(&state.diffs).not_syncing(id)?;
    let presets = state.presets.clone();
    let profile = blocking(move || {
        let presets = lock(&presets);
        let mut sync = presets.profiles().get(id)?.sync;
        sync.filter.folders = change(&sync.filter.folders, sync.source.as_deref())?;
        Ok(presets.profiles().update_sync(id, sync)?)
    })
    .await?;
    lock(&state.diffs).discard(id);
    Ok(profile)
}
