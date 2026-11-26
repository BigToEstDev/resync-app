use resync_core::settings::Settings;
use tauri::State;

use crate::error::CommandError;
use crate::state::{AppState, blocking, lock};

#[tauri::command]
pub async fn settings_get(state: State<'_, AppState>) -> Result<Settings, CommandError> {
    let settings = state.settings.clone();
    blocking(move || Ok(lock(&settings).load())).await
}

/// Saves all the settings at once and returns them as saved. A changed global filter forgets every diff -
/// what is scanned is another now; `syncBusy` then while a profile is synced.
#[tauri::command]
pub async fn settings_update(
    state: State<'_, AppState>,
    settings: Settings,
) -> Result<Settings, CommandError> {
    let store = state.settings.clone();
    let before = blocking(move || Ok(lock(&store).load().filter)).await?;
    save(&state, settings, before).await
}

/// Saves `settings`; `filter_before` - the global filter they replace.
pub async fn save(
    state: &AppState,
    settings: Settings,
    filter_before: Vec<std::path::PathBuf>,
) -> Result<Settings, CommandError> {
    let filter_changed = settings.filter != filter_before;
    if filter_changed {
        lock(&state.diffs).none_syncing()?;
    }
    let store = state.settings.clone();
    let saved = blocking(move || {
        lock(&store)
            .save(&settings)
            .map_err(|e| CommandError::unexpected("settings", e))?;
        Ok(settings)
    })
    .await?;
    if filter_changed {
        lock(&state.diffs).discard_all();
    }
    Ok(saved)
}
