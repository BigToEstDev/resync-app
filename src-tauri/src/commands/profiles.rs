use resync_core::profile::{PresetId, Profile, ProfileId, SyncPair};
use tauri::State;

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

/// A new profile in the preset: unique in it, no more than the limit in it.
#[tauri::command]
pub async fn profile_create(
    state: State<'_, AppState>,
    preset_id: String,
    name: String,
) -> Result<Profile, CommandError> {
    let preset = parse_preset(&preset_id)?;
    let presets = state.presets.clone();
    blocking(move || Ok(lock(&presets).create_profile(preset, &name)?)).await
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

/// Replaces the folders and the direction; `samePath` / `nestedPath` when they may not be synced,
/// `syncBusy` while the profile is synced.
#[tauri::command]
pub async fn profile_update_sync(
    state: State<'_, AppState>,
    id: String,
    sync: SyncPair,
) -> Result<Profile, CommandError> {
    let id = parse_profile(&id)?;
    lock(&state.diffs).not_syncing(id)?;
    let presets = state.presets.clone();
    blocking(move || Ok(lock(&presets).profiles().update_sync(id, sync)?)).await
}

pub fn parse_profile(raw: &str) -> Result<ProfileId, CommandError> {
    ProfileId::parse(raw).ok_or(CommandError::NotFound)
}

pub fn parse_preset(raw: &str) -> Result<PresetId, CommandError> {
    PresetId::parse(raw).ok_or(CommandError::NotFound)
}
