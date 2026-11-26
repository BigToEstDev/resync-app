//! The folders not synced: adding to the global filter and to a profile's, what of the global one a
//! profile has. A folder is taken away by saving the list without it (`settings_update`,
//! `profile_update_sync`).

use std::path::PathBuf;

use resync_core::filter::{add_global, add_to_pair, check_pair, global_inside};
use resync_core::profile::Profile;
use resync_core::settings::Settings;
use tauri::State;

use crate::commands::profiles::parse_profile;
use crate::commands::settings::save;
use crate::error::CommandError;
use crate::state::{AppState, blocking, lock};

/// Adds `folder` to the global filter - see `add_global` for the refusals - and returns the settings as
/// saved; every diff is forgotten.
#[tauri::command]
pub async fn settings_filter_add(
    state: State<'_, AppState>,
    folder: PathBuf,
) -> Result<Settings, CommandError> {
    let store = state.settings.clone();
    let (settings, before) = blocking(move || {
        let settings = lock(&store).load();
        let filter = add_global(&settings.filter, &folder)?;
        let before = settings.filter.clone();
        Ok((Settings { filter, ..settings }, before))
    })
    .await?;
    save(&state, settings, before).await
}

/// Adds `folder` - inside the source - to the profile's filter, kept as its path from the source; see
/// `add_to_pair` for the refusals. `syncBusy` while the profile is synced.
#[tauri::command]
pub async fn profile_filter_add(
    state: State<'_, AppState>,
    id: String,
    folder: PathBuf,
) -> Result<Profile, CommandError> {
    let id = parse_profile(&id)?;
    lock(&state.diffs).not_syncing(id)?;
    let presets = state.presets.clone();
    let profile = blocking(move || {
        let presets = lock(&presets);
        let mut sync = presets.profiles().get(id)?.sync;
        sync.filter = add_to_pair(&sync.filter, sync.source.as_deref(), &folder)?;
        Ok(presets.profiles().update_sync(id, sync)?)
    })
    .await?;
    lock(&state.diffs).discard(id);
    Ok(profile)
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
        Ok(check_pair(&sync, &global)?)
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
            .flat_map(|root| global_inside(&global, root))
            .collect())
    })
    .await
}

pub async fn global_filter(state: &AppState) -> Result<Vec<PathBuf>, CommandError> {
    let settings = state.settings.clone();
    blocking(move || Ok(lock(&settings).load().filter)).await
}
