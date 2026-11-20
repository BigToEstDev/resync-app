use resync_core::profile::{Profile, ProfileId, arrange};
use tauri::State;

use crate::error::CommandError;
use crate::state::{AppState, blocking, lock};

/// Every profile in the order of the tabs: as the user arranged them, the newer ones after.
#[tauri::command]
pub async fn profiles_list(state: State<'_, AppState>) -> Result<Vec<Profile>, CommandError> {
    let profiles = state.profiles.clone();
    let session = state.session.clone();
    blocking(move || {
        let all = lock(&profiles).list()?;
        let order = lock(&session).load().tab_order;
        Ok(arrange(all, &order))
    })
    .await
}

#[tauri::command]
pub async fn profile_create(
    state: State<'_, AppState>,
    name: String,
) -> Result<Profile, CommandError> {
    let profiles = state.profiles.clone();
    blocking(move || Ok(lock(&profiles).create(&name)?)).await
}

#[tauri::command]
pub async fn profile_delete(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    let id = ProfileId::parse(&id).ok_or(CommandError::NotFound)?;
    let profiles = state.profiles.clone();
    blocking(move || Ok(lock(&profiles).delete(id)?)).await
}
