use std::sync::{Arc, Mutex};

use resync_core::profile::ProfileId;
use resync_core::session::{FsSessionStore, Session};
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
    let active_profile = id.as_deref().map(parse_id).transpose()?;
    update(state.session.clone(), move |s| {
        s.active_profile = active_profile
    })
    .await
}

/// Remembers the order of the tabs - the ids of every profile, as the user arranged them.
#[tauri::command]
pub async fn profiles_reorder(
    state: State<'_, AppState>,
    ids: Vec<String>,
) -> Result<(), CommandError> {
    let tab_order = ids
        .iter()
        .map(|id| parse_id(id))
        .collect::<Result<Vec<_>, _>>()?;
    update(state.session.clone(), move |s| s.tab_order = tab_order).await
}

fn parse_id(raw: &str) -> Result<ProfileId, CommandError> {
    ProfileId::parse(raw).ok_or(CommandError::NotFound)
}

/// Changes one part of the session and keeps the rest - read, change and write under one lock.
async fn update(
    session: Arc<Mutex<FsSessionStore>>,
    change: impl FnOnce(&mut Session) + Send + 'static,
) -> Result<(), CommandError> {
    blocking(move || {
        let store = lock(&session);
        let mut current = store.load();
        change(&mut current);
        store
            .save(&current)
            .map_err(|e| CommandError::unexpected("session", e))
    })
    .await
}
