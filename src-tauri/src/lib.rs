mod commands;
mod diffs;
mod error;
mod logging;
mod progress;
mod state;

use tauri::Manager;

use crate::state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    logging::install();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            app.manage(AppState::new(&data_dir));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::diff::diff_build,
            commands::diff::diff_get,
            commands::diff::diff_children,
            commands::diff::diff_toggle,
            commands::diff::diff_resolve,
            commands::diff::diff_cancel,
            commands::filter::settings_filter_get,
            commands::filter::settings_filter_add,
            commands::filter::settings_filter_remove,
            commands::filter::profile_filter_add,
            commands::filter::diff_filter_add,
            commands::filter::profile_filter_remove,
            commands::filter::profile_filter_check,
            commands::filter::profile_filter_global,
            commands::presets::presets_list,
            commands::presets::preset_get,
            commands::presets::preset_create,
            commands::presets::preset_rename,
            commands::presets::preset_delete,
            commands::profiles::profiles_list,
            commands::profiles::profile_baseline_forget,
            commands::profiles::profiles_reorder,
            commands::profiles::profiles_set_active,
            commands::profiles::profile_create,
            commands::profiles::profile_delete,
            commands::profiles::profile_rename,
            commands::profiles::profile_get,
            commands::profiles::profile_update_sync,
            commands::profiles::profiles_set_deletion,
            commands::session::session_get,
            commands::session::session_set_active_preset,
            commands::settings::settings_get,
            commands::settings::settings_update,
            commands::sync::sync_check,
            commands::sync::sync_run,
            commands::sync::sync_cancel,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
