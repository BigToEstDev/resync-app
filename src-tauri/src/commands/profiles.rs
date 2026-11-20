use resync_core::profile::{Profile, ProfileId};
use tauri::State;

use crate::error::CommandError;
use crate::state::{AppState, blocking, lock};

/// Every profile, oldest first - the tabs.
#[tauri::command]
pub async fn profiles_list(state: State<'_, AppState>) -> Result<Vec<Profile>, CommandError> {
    let profiles = state.profiles.clone();
    blocking(move || Ok(lock(&profiles).list()?)).await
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
