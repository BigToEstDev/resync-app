use resync_core::profile::Preset;
use tauri::State;

use super::profiles::{forget_baselines, parse_preset};
use crate::error::CommandError;
use crate::state::{AppState, blocking, lock};

/// Every preset, oldest first.
#[tauri::command]
pub async fn presets_list(state: State<'_, AppState>) -> Result<Vec<Preset>, CommandError> {
    let presets = state.presets.clone();
    blocking(move || Ok(lock(&presets).list()?)).await
}

/// One preset with its tabs - their order and the active one.
#[tauri::command]
pub async fn preset_get(state: State<'_, AppState>, id: String) -> Result<Preset, CommandError> {
    let id = parse_preset(&id)?;
    let presets = state.presets.clone();
    blocking(move || Ok(lock(&presets).get(id)?)).await
}

/// `syncBusy` while a profile is synced.
#[tauri::command]
pub async fn preset_create(
    state: State<'_, AppState>,
    name: String,
) -> Result<Preset, CommandError> {
    lock(&state.diffs).none_syncing()?;
    let presets = state.presets.clone();
    blocking(move || Ok(lock(&presets).create(&name)?)).await
}

/// `syncBusy` while a profile is synced.
#[tauri::command]
pub async fn preset_rename(
    state: State<'_, AppState>,
    id: String,
    name: String,
) -> Result<Preset, CommandError> {
    let id = parse_preset(&id)?;
    lock(&state.diffs).none_syncing()?;
    let presets = state.presets.clone();
    blocking(move || Ok(lock(&presets).rename(id, &name)?)).await
}

/// The preset with its profiles, and their diffs; `lastPreset` for the only one, `syncBusy` while a
/// profile is synced.
#[tauri::command]
pub async fn preset_delete(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    let id = parse_preset(&id)?;
    lock(&state.diffs).none_syncing()?;
    let presets = state.presets.clone();
    let deleted = blocking(move || {
        let presets = lock(&presets);
        let profiles = presets.profiles().list(id)?;
        presets.delete(id)?;
        Ok(profiles)
    })
    .await?;

    let ids: Vec<_> = deleted.iter().map(|profile| profile.id).collect();
    {
        let mut diffs = lock(&state.diffs);
        for &id in &ids {
            diffs.discard(id);
        }
    }
    forget_baselines(&state, ids).await;
    Ok(())
}
