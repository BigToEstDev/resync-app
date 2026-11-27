use resync_core::filter::check_pair;
use resync_core::profile::{PresetId, Profile, ProfileId, SyncPair};
use resync_core::sync::DeletionMode;
use tauri::State;

use crate::commands::filter::global_filter;
use crate::error::CommandError;
use crate::state::{AppState, blocking, lock};

/// The profiles of the preset in the order of its tabs: as the user arranged them, the newer ones after.
#[tauri::command]
pub async fn profiles_list(
    state: State<'_, AppState>,
    preset_id: String,
) -> Result<Vec<Profile>, CommandError> {
    let preset = parse_preset(&preset_id)?;
    let presets = state.presets.clone();
    blocking(move || Ok(lock(&presets).tabs(preset)?)).await
}

/// Remembers the order of the tabs of the preset - the ids of its profiles, as the user arranged them.
#[tauri::command]
pub async fn profiles_reorder(
    state: State<'_, AppState>,
    preset_id: String,
    ids: Vec<String>,
) -> Result<(), CommandError> {
    let preset = parse_preset(&preset_id)?;
    let order = ids
        .iter()
        .map(|id| parse_profile(id))
        .collect::<Result<Vec<_>, _>>()?;
    let presets = state.presets.clone();
    blocking(move || {
        lock(&presets).set_tab_order(preset, order)?;
        Ok(())
    })
    .await
}

/// Remembers the active tab of the preset; `None` when it has no tabs left.
#[tauri::command]
pub async fn profiles_set_active(
    state: State<'_, AppState>,
    preset_id: String,
    id: Option<String>,
) -> Result<(), CommandError> {
    let preset = parse_preset(&preset_id)?;
    let profile = id.as_deref().map(parse_profile).transpose()?;
    let presets = state.presets.clone();
    blocking(move || {
        lock(&presets).set_active_profile(preset, profile)?;
        Ok(())
    })
    .await
}

/// A new profile in the preset: unique in it, no more than the limit in it; its deleted files go as the
/// settings say now - the profile's own mode from then on.
#[tauri::command]
pub async fn profile_create(
    state: State<'_, AppState>,
    preset_id: String,
    name: String,
) -> Result<Profile, CommandError> {
    let preset = parse_preset(&preset_id)?;
    let presets = state.presets.clone();
    let settings = state.settings.clone();
    blocking(move || {
        let deletion = lock(&settings).load().deletion;
        Ok(lock(&presets).create_profile(preset, &name, deletion)?)
    })
    .await
}

/// Gives every profile of every preset the mode of the deleted files; their versions folders stay.
/// `syncBusy` while any profile is synced.
#[tauri::command]
pub async fn profiles_set_deletion(
    state: State<'_, AppState>,
    deletion: DeletionMode,
) -> Result<(), CommandError> {
    lock(&state.diffs).none_syncing()?;
    let presets = state.presets.clone();
    blocking(move || Ok(lock(&presets).profiles().set_deletion_of_all(deletion)?)).await
}

#[tauri::command]
pub async fn profile_delete(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    let id = parse_profile(&id)?;
    lock(&state.diffs).not_syncing(id)?;
    let presets = state.presets.clone();
    blocking(move || Ok(lock(&presets).profiles().delete(id)?)).await?;
    lock(&state.diffs).discard(id);
    Ok(())
}

/// A new name: the same failures as at `profile_create` but the limit; `syncBusy` while the profile is
/// synced.
#[tauri::command]
pub async fn profile_rename(
    state: State<'_, AppState>,
    id: String,
    name: String,
) -> Result<Profile, CommandError> {
    let id = parse_profile(&id)?;
    lock(&state.diffs).not_syncing(id)?;
    let presets = state.presets.clone();
    blocking(move || Ok(lock(&presets).profiles().rename(id, &name)?)).await
}

#[tauri::command]
pub async fn profile_get(state: State<'_, AppState>, id: String) -> Result<Profile, CommandError> {
    let id = parse_profile(&id)?;
    let presets = state.presets.clone();
    blocking(move || Ok(lock(&presets).profiles().get(id)?)).await
}

/// Replaces the folders, the direction and how the sync goes - not the filter; `samePath` / `nestedPath` /
/// `versionsSamePath` / `versionsNestedPath` when they may not be synced,
/// `sourceFiltered` / `destinationFiltered` when a folder is in the global filter,
/// `syncBusy` while the profile is synced.
#[tauri::command]
pub async fn profile_update_sync(
    state: State<'_, AppState>,
    id: String,
    sync: SyncPair,
) -> Result<Profile, CommandError> {
    let id = parse_profile(&id)?;
    lock(&state.diffs).not_syncing(id)?;
    let global = global_filter(&state).await?;
    check_pair(&sync, &global.folders)?;
    let presets = state.presets.clone();
    blocking(move || {
        let presets = lock(&presets);
        // The filter is changed only folder by folder (`profile_filter_add` / `profile_filter_remove`)
        let filter = presets.profiles().get(id)?.sync.filter;
        Ok(presets
            .profiles()
            .update_sync(id, SyncPair { filter, ..sync })?)
    })
    .await
}

pub fn parse_profile(raw: &str) -> Result<ProfileId, CommandError> {
    ProfileId::parse(raw).ok_or(CommandError::NotFound)
}

pub fn parse_preset(raw: &str) -> Result<PresetId, CommandError> {
    PresetId::parse(raw).ok_or(CommandError::NotFound)
}
