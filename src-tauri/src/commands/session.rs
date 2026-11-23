use resync_core::session::Session;
use tauri::State;

use super::profiles::parse_preset;
use crate::error::CommandError;
use crate::state::{AppState, blocking, lock};

#[tauri::command]
pub async fn session_get(state: State<'_, AppState>) -> Result<Session, CommandError> {
    let session = state.session.clone();
    blocking(move || Ok(lock(&session).load())).await
}

/// Remembers the active preset - the one switched to; `syncBusy` while a profile is synced.
#[tauri::command]
pub async fn session_set_active_preset(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), CommandError> {
    let active_preset = Some(parse_preset(&id)?);
    lock(&state.diffs).none_syncing()?;
    let session = state.session.clone();
    blocking(move || {
        let store = lock(&session);
        let mut current = store.load();
        current.active_preset = active_preset;
        store
            .save(&current)
            .map_err(|e| CommandError::unexpected("session", e))
    })
    .await
}
