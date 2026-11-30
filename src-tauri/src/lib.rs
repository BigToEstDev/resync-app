mod commands;
mod diffs;
mod dirs;
mod error;
mod logging;
mod progress;
mod state;

use tauri::{Manager, WebviewWindowBuilder};

use crate::dirs::AppDirs;
use crate::state::AppState;

/// The window of the app, in `tauri.conf.json` - with `create: false`, built in `setup`.
const MAIN_WINDOW: &str = "main";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    logging::install();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let dirs = AppDirs::resolve(app.handle())?;
            app.manage(AppState::new(&dirs.data));
            // Created here, not by the config: the webview's folder is ours, not the identifier's
            let main = app
                .config()
                .app
                .windows
                .iter()
                .find(|window| window.label == MAIN_WINDOW)
                .ok_or("no main window in the config")?
                .clone();
            WebviewWindowBuilder::from_config(app.handle(), &main)?
                .data_directory(dirs.webview)
                .build()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app::app_info,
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
