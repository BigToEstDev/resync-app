//! The sync core of ReSync: comparing folders and applying the changes.
//!
//! Knows nothing of Tauri or the UI - the shell (`src-tauri`) exposes it through typed commands, and
//! everything here is tested on its own (`cargo test -p resync-core`). Filled step by step.

pub mod baseline;
pub mod cancel;
pub mod diff;
pub mod filter;
pub mod fs_name;
pub mod profile;
pub mod session;
pub mod settings;
pub mod sync;

mod json_file;
