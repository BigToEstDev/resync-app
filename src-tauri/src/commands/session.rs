use resync_core::profile::ProfileId;
use resync_core::session::Session;
use tauri::State;

use crate::error::CommandError;
use crate::state::{AppState, blocking, lock};

#[tauri::command]
pub async fn session_get(state: State<'_, AppState>) -> Result<Session, CommandError> {
    let session = state.session.clone();
    blocking(move || Ok(lock(&session).load())).await
}

/// Remembers the active tab; `None` when there are no tabs left.
#[tauri::command]
pub async fn session_set_active(
    state: State<'_, AppState>,
    id: Option<String>,
) -> Result<(), CommandError> {
    let active_profile = match id {
        Some(raw) => Some(ProfileId::parse(&raw).ok_or(CommandError::NotFound)?),
        None => None,
    };
    let session = state.session.clone();
    blocking(move || {
        let store = lock(&session);
        let mut current = store.load();
        current.active_profile = active_profile;
        store
            .save(&current)
            .map_err(|e| CommandError::unexpected("session", e))
    })
    .await
}
