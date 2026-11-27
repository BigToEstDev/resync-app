//! What is not synced: the global filter of the settings and the filter of a profile, rule by rule - a
//! folder, a file or a mask, also a node of its diff; what of the global one a profile has.

use std::path::Path;

use resync_core::diff::NodeId;
use resync_core::filter::{
    FilterError, FilterRules, RuleKind, add_global_rule, add_node, add_pair_rule, check_pair,
    global_in_pair, remove_rule,
};
use resync_core::profile::{Profile, ProfileId};
use tauri::State;

use crate::commands::profiles::parse_profile;
use crate::diffs::RunId;
use crate::error::CommandError;
use crate::state::{AppState, blocking, lock};

/// The global filter.
#[tauri::command]
pub async fn settings_filter_get(state: State<'_, AppState>) -> Result<FilterRules, CommandError> {
    global_filter(&state).await
}

/// Adds the rule `value` of `kind` - an absolute path or a mask - to the global filter; see
/// `add_global_rule` for the refusals. Returns the filter as saved. What is scanned changes for every
/// profile: not while one is synced, every diff is forgotten.
#[tauri::command]
pub async fn settings_filter_add(
    state: State<'_, AppState>,
    kind: RuleKind,
    value: String,
) -> Result<FilterRules, CommandError> {
    change_global(&state, move |filter| add_global_rule(filter, kind, &value)).await
}

/// Takes the rule `value` of `kind` out of the global filter; as at `settings_filter_add`.
#[tauri::command]
pub async fn settings_filter_remove(
    state: State<'_, AppState>,
    kind: RuleKind,
    value: String,
) -> Result<FilterRules, CommandError> {
    change_global(&state, move |filter| Ok(remove_rule(filter, kind, &value))).await
}

/// Adds the rule `value` of `kind` - a path inside the source, kept from there, or a mask - to the
/// profile's filter; see `add_pair_rule` for the refusals. Not while the profile is synced; its diff is
/// forgotten.
#[tauri::command]
pub async fn profile_filter_add(
    state: State<'_, AppState>,
    id: String,
    kind: RuleKind,
    value: String,
) -> Result<Profile, CommandError> {
    let id = parse_profile(&id)?;
    change_own(&state, id, move |filter, source| {
        add_pair_rule(filter, kind, source, &value)
    })
    .await
}

/// Takes the rule `value` of `kind` - as the filter has it - out of the profile's filter; as at
/// `profile_filter_add`.
#[tauri::command]
pub async fn profile_filter_remove(
    state: State<'_, AppState>,
    id: String,
    kind: RuleKind,
    value: String,
) -> Result<Profile, CommandError> {
    let id = parse_profile(&id)?;
    change_own(&state, id, move |filter, _| {
        Ok(remove_rule(filter, kind, &value))
    })
    .await
}

/// Adds the node `node` of the profile's diff `run` to the profile's filter - a folder or a file by its
/// path from the root of the pair; see `add_node` for the refusals. As at `profile_filter_add`: not while
/// the profile is synced, its diff is forgotten.
#[tauri::command]
pub async fn diff_filter_add(
    state: State<'_, AppState>,
    id: String,
    run: RunId,
    node: NodeId,
) -> Result<Profile, CommandError> {
    let id = parse_profile(&id)?;
    let tree = lock(&state.diffs).tree(id, run)?;
    change_own(&state, id, move |filter, _| add_node(filter, &tree, node)).await
}

/// `sourceFiltered` / `destinationFiltered` when a folder of the profile is in the global filter.
#[tauri::command]
pub async fn profile_filter_check(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), CommandError> {
    let id = parse_profile(&id)?;
    let global = global_filter(&state).await?;
    let presets = state.presets.clone();
    blocking(move || {
        let sync = lock(&presets).profiles().get(id)?.sync;
        Ok(check_pair(&sync, &global.folders)?)
    })
    .await
}

/// What of the global filter acts in the profile: its folders and files inside the source or the
/// destination, every mask.
#[tauri::command]
pub async fn profile_filter_global(
    state: State<'_, AppState>,
    id: String,
) -> Result<FilterRules, CommandError> {
    let id = parse_profile(&id)?;
    let global = global_filter(&state).await?;
    let presets = state.presets.clone();
    blocking(move || {
        let sync = lock(&presets).profiles().get(id)?.sync;
        let roots = [sync.source.as_deref(), sync.destination.as_deref()];
        Ok(global_in_pair(&global, roots.into_iter().flatten()))
    })
    .await
}

pub async fn global_filter(state: &AppState) -> Result<FilterRules, CommandError> {
    let settings = state.settings.clone();
    blocking(move || Ok(lock(&settings).load().filter)).await
}

async fn change_global(
    state: &AppState,
    change: impl FnOnce(&FilterRules) -> Result<FilterRules, FilterError> + Send + 'static,
) -> Result<FilterRules, CommandError> {
    lock(&state.diffs).none_syncing()?;
    let store = state.settings.clone();
    let filter = blocking(move || {
        let store = lock(&store);
        let mut settings = store.load();
        settings.filter = change(&settings.filter)?;
        store
            .save(&settings)
            .map_err(|e| CommandError::unexpected("settings", e))?;
        Ok(settings.filter)
    })
    .await?;
    lock(&state.diffs).discard_all();
    Ok(filter)
}

async fn change_own(
    state: &AppState,
    id: ProfileId,
    change: impl FnOnce(&FilterRules, Option<&Path>) -> Result<FilterRules, FilterError>
    + Send
    + 'static,
) -> Result<Profile, CommandError> {
    lock(&state.diffs).not_syncing(id)?;
    let presets = state.presets.clone();
    let profile = blocking(move || {
        let presets = lock(&presets);
        let mut sync = presets.profiles().get(id)?.sync;
        sync.filter = change(&sync.filter, sync.source.as_deref())?;
        Ok(presets.profiles().update_sync(id, sync)?)
    })
    .await?;
    lock(&state.diffs).discard(id);
    Ok(profile)
}
