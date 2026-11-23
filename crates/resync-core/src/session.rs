//! What the app restores on the next launch: the active preset. The tabs of each preset - their order
//! and the active one - are kept in the preset itself.

use std::io;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::json_file;
use crate::profile::{PresetId, ProfileId};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    /// May point to a preset deleted since - the UI falls back to the first one.
    #[serde(default)]
    pub active_preset: Option<PresetId>,
}

/// The tabs as a session of the version before the presets kept them - moved into the first preset by
/// `profile::migrate`.
#[derive(Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct LegacyTabs {
    pub active_profile: Option<ProfileId>,
    pub tab_order: Vec<ProfileId>,
}

/// The session as one file. A missing or broken file is an empty session: losing the active preset is not
/// worth failing the start of the app.
pub struct FsSessionStore {
    path: PathBuf,
}

impl FsSessionStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn load(&self) -> Session {
        self.read_or_default("session")
    }

    pub fn save(&self, session: &Session) -> io::Result<()> {
        json_file::write_atomic(&self.path, session)
    }

    pub(crate) fn load_legacy_tabs(&self) -> LegacyTabs {
        self.read_or_default("the tabs of the session")
    }

    fn read_or_default<T: Default + serde::de::DeserializeOwned>(&self, what: &str) -> T {
        match json_file::read(&self.path) {
            Ok(value) => value.unwrap_or_default(),
            Err(e) => {
                log::warn!("starting with no {what}, {}: {e}", self.path.display());
                T::default()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_loads_the_active_preset() {
        let dir = tempfile::tempdir().unwrap();
        let store = FsSessionStore::new(dir.path().join("session.json"));
        let session = Session {
            active_preset: Some(PresetId::new()),
        };

        store.save(&session).unwrap();
        assert_eq!(store.load(), session);
    }

    #[test]
    fn reads_the_tabs_of_an_older_session() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("session.json");
        let (a, b) = (ProfileId::new(), ProfileId::new());
        std::fs::write(
            &path,
            format!(r#"{{ "activeProfile": "{b}", "tabOrder": ["{a}", "{b}"] }}"#),
        )
        .unwrap();
        let store = FsSessionStore::new(&path);

        assert_eq!(store.load(), Session::default());
        assert_eq!(
            store.load_legacy_tabs(),
            LegacyTabs {
                active_profile: Some(b),
                tab_order: vec![a, b],
            }
        );
    }

    #[test]
    fn a_missing_or_broken_file_is_an_empty_session() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("session.json");
        let store = FsSessionStore::new(&path);
        assert_eq!(store.load(), Session::default());

        std::fs::write(&path, b"{").unwrap();
        assert_eq!(store.load(), Session::default());
        assert_eq!(store.load_legacy_tabs(), LegacyTabs::default());
    }
}
