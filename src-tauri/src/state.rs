use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

use resync_core::profile::{FsProfileStore, Profiles};
use resync_core::session::FsSessionStore;
use resync_core::settings::FsSettingsStore;

use crate::diffs::Diffs;
use crate::error::CommandError;

/// What the commands share, in the app's data folder: `profiles/<id>.json`, `session.json` and
/// `settings.json`; the diffs - in memory only.
///
/// Each part is behind its own lock: the checks of creating a profile and its save happen as one step.
pub struct AppState {
    pub profiles: Arc<Mutex<Profiles<FsProfileStore>>>,
    pub session: Arc<Mutex<FsSessionStore>>,
    pub settings: Arc<Mutex<FsSettingsStore>>,
    pub diffs: Arc<Mutex<Diffs>>,
}

impl AppState {
    pub fn new(data_dir: &Path) -> Self {
        Self {
            profiles: Arc::new(Mutex::new(Profiles::new(FsProfileStore::new(
                data_dir.join("profiles"),
            )))),
            session: Arc::new(Mutex::new(FsSessionStore::new(
                data_dir.join("session.json"),
            ))),
            settings: Arc::new(Mutex::new(FsSettingsStore::new(
                data_dir.join("settings.json"),
            ))),
            diffs: Arc::default(),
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
