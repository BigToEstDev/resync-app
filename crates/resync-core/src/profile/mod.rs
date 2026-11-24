//! Sync profiles - what a tab of the app is - and presets, the sets of them the app switches between.
//! Each one is kept in its own file; the rules on them (unique names, how many) are in `Profiles` and
//! `Presets`; `migrate` brings the files of an older version to the current one.

mod error;
mod fs_store;
mod id;
mod migration;
mod model;
mod name;
mod order;
mod preset;
mod presets;
mod profiles;
mod ready;
mod store;
mod sync_pair;

pub use error::ProfileError;
pub use fs_store::{FsPresetStore, FsProfileStore, FsStore};
pub use migration::migrate;
pub use model::{Profile, ProfileId};
pub use name::{MAX_NAME_CHARS, ProfileName};
pub use order::arrange;
pub use preset::{DEFAULT_PRESET_NAME, Preset, PresetId};
pub use presets::{MAX_PRESETS, Presets};
pub use profiles::{MAX_PROFILES, Profiles};
pub(crate) use ready::folder;
pub use ready::{NotReady, check_ready};
pub use store::{Record, Store};
pub use sync_pair::{SyncDirection, SyncPair};
