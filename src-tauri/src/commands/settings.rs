use resync_core::settings::Settings;
use tauri::State;

use crate::error::CommandError;
use crate::state::{AppState, blocking, lock};

#[tauri::command]
pub async fn settings_get(state: State<'_, AppState>) -> Result<Settings, CommandError> {
    let settings = state.settings.clone();
    blocking(move || Ok(lock(&settings).load())).await
}

/// Saves all the settings at once and returns them as saved.
#[tauri::command]
pub async fn settings_update(
    state: State<'_, AppState>,
    settings: Settings,
) -> Result<Settings, CommandError> {
    let store = state.settings.clone();
    blocking(move || {
        lock(&store)
            .save(&settings)
            .map_err(|e| CommandError::unexpected("settings", e))?;
        Ok(settings)
    })
    .await
}
