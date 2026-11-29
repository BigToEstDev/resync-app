use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

use resync_core::baseline::BaselineStore;
use resync_core::profile::{FsPresetStore, FsProfileStore, Presets, Profiles, migrate};
use resync_core::session::FsSessionStore;
use resync_core::settings::FsSettingsStore;

use crate::diffs::Diffs;
use crate::error::CommandError;

pub type AppPresets = Presets<FsPresetStore, FsProfileStore>;

/// What the commands share, in the app's data folder: `presets/<id>.json`, `profiles/<id>.json`,
/// `baselines/<profile id>.json`, `session.json` and `settings.json`; the diffs - in memory only.
///
/// Each part is behind its own lock: the checks of creating a preset or a profile and its save happen as
/// one step. Two locks are taken in the order of the fields.
pub struct AppState {
    pub presets: Arc<Mutex<AppPresets>>,
    pub session: Arc<Mutex<FsSessionStore>>,
    pub settings: Arc<Mutex<FsSettingsStore>>,
    pub diffs: Arc<Mutex<Diffs>>,
    /// No lock: a profile is never diffed and synced at once ([`Diffs`]), each file is written whole.
    pub baselines: Arc<BaselineStore>,
}

impl AppState {
    /// Brings the data of an older version to the current one first. A failure is logged and the app
    /// starts anyway: what can be read is shown, the next start tries again.
    pub fn new(data_dir: &Path) -> Self {
        let profiles_dir = data_dir.join("profiles");
        let preset_store = FsPresetStore::new(data_dir.join("presets"));
        let session = FsSessionStore::new(data_dir.join("session.json"));
        if let Err(e) = migrate(&profiles_dir, &preset_store, &session) {
            log::error!("the data could not be migrated: {e}");
        }
        let settings = FsSettingsStore::new(data_dir.join("settings.json"));
        settings.migrate();

        Self {
            presets: Arc::new(Mutex::new(Presets::new(
                preset_store,
                Profiles::new(FsProfileStore::new(profiles_dir)),
            ))),
            session: Arc::new(Mutex::new(session)),
            settings: Arc::new(Mutex::new(settings)),
            diffs: Arc::default(),
            baselines: Arc::new(BaselineStore::new(data_dir.join("baselines"))),
        }
    }
}

/// The data is on the disk, not in the guarded value: a command that panicked leaves nothing half-done
/// in memory, so a poisoned lock is still safe to take.
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Runs file work off the async runtime, so that a slow disk never blocks other commands.
pub async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, CommandError> + Send + 'static,
) -> Result<T, CommandError> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| CommandError::unexpected("blocking task", e))?
}
