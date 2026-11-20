//! What the app restores on the next launch: the active tab and the order of the tabs.

use std::io;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::json_file;
use crate::profile::ProfileId;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    /// May point to a profile deleted since - the UI falls back to the first tab.
    pub active_profile: Option<ProfileId>,
    /// The order of the tabs as the user arranged it; see `profile::arrange`. Absent in a file of an
    /// older version - then the order of creation.
    #[serde(default)]
    pub tab_order: Vec<ProfileId>,
}

/// The session as one file. A missing or broken file is an empty session: losing the active tab is not
/// worth failing the start of the app.
pub struct FsSessionStore {
    path: PathBuf,
}

impl FsSessionStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn load(&self) -> Session {
        match json_file::read(&self.path) {
            Ok(session) => session.unwrap_or_default(),
            Err(e) => {
                log::warn!(
                    "starting with an empty session, {}: {e}",
                    self.path.display()
                );
                Session::default()
            }
        }
    }

    pub fn save(&self, session: &Session) -> io::Result<()> {
        json_file::write_atomic(&self.path, session)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_loads_the_active_profile() {
        let dir = tempfile::tempdir().unwrap();
        let store = FsSessionStore::new(dir.path().join("session.json"));
        let session = Session {
            active_profile: Some(ProfileId::new()),
            tab_order: vec![ProfileId::new(), ProfileId::new()],
        };

        store.save(&session).unwrap();
        assert_eq!(store.load(), session);
    }

    #[test]
    fn a_file_without_the_order_has_none() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("session.json");
        std::fs::write(&path, br#"{ "activeProfile": null }"#).unwrap();

        assert_eq!(FsSessionStore::new(&path).load(), Session::default());
    }

    #[test]
    fn a_missing_or_broken_file_is_an_empty_session() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("session.json");
        let store = FsSessionStore::new(&path);
        assert_eq!(store.load(), Session::default());

        std::fs::write(&path, b"{").unwrap();
        assert_eq!(store.load(), Session::default());
    }
}
