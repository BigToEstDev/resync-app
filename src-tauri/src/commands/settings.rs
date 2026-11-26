use resync_core::settings::Settings;
use tauri::State;

use crate::error::CommandError;
use crate::state::{AppState, blocking, lock};

#[tauri::command]
pub async fn settings_get(state: State<'_, AppState>) -> Result<Settings, CommandError> {
    let settings = state.settings.clone();
    blocking(move || Ok(lock(&settings).load())).await
}

/// Saves all the settings at once and returns them as saved. The global filter stays as it is - it is
/// changed only folder by folder (`settings_filter_add` / `settings_filter_remove`), so that a change of
/// another setting never takes back a folder added meanwhile.
#[tauri::command]
pub async fn settings_update(
    state: State<'_, AppState>,
    settings: Settings,
) -> Result<Settings, CommandError> {
    let store = state.settings.clone();
    blocking(move || {
        let store = lock(&store);
        let settings = Settings {
            filter: store.load().filter,
            ..settings
        };
        store
            .save(&settings)
            .map_err(|e| CommandError::unexpected("settings", e))?;
        Ok(settings)
    })
    .await
}
