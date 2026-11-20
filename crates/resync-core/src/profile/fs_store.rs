use std::fs;
use std::io;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::{Profile, ProfileError, ProfileId, ProfileStore};
use crate::json_file;

/// The version of the file of a profile; a newer app migrates an older file by it.
const FORMAT_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct ProfileFile {
    version: u32,
    #[serde(flatten)]
    profile: Profile,
}

/// Profiles as files: `<dir>/<id>.json`, one per profile.
pub struct FsProfileStore {
    dir: PathBuf,
}

impl FsProfileStore {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    fn path_of(&self, id: ProfileId) -> PathBuf {
        self.dir.join(format!("{id}.json"))
    }
}

impl ProfileStore for FsProfileStore {
    /// A file that cannot be read is skipped with a warning: one broken profile must not hide the rest.
    fn load_all(&self) -> Result<Vec<Profile>, ProfileError> {
        let entries = match fs::read_dir(&self.dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e.into()),
        };

        let mut profiles = Vec::new();
        for entry in entries {
            let path = entry?.path();
            if path.extension().is_none_or(|ext| ext != "json") {
                continue;
            }
            match json_file::read::<ProfileFile>(&path) {
                Ok(Some(file)) => profiles.push(file.profile),
                Ok(None) => {}
                Err(e) => log::warn!("skipping the profile {}: {e}", path.display()),
            }
        }
        profiles.sort_by_key(|p| p.created_at);
        Ok(profiles)
    }

    fn load(&self, id: ProfileId) -> Result<Profile, ProfileError> {
        json_file::read::<ProfileFile>(&self.path_of(id))?
            .map(|file| file.profile)
            .ok_or(ProfileError::NotFound)
    }

    fn save(&self, profile: &Profile) -> Result<(), ProfileError> {
        let file = ProfileFile {
            version: FORMAT_VERSION,
            profile: profile.clone(),
        };
        json_file::write_atomic(&self.path_of(profile.id), &file)?;
        Ok(())
    }

    fn remove(&self, id: ProfileId) -> Result<(), ProfileError> {
        match fs::remove_file(self.path_of(id)) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Err(ProfileError::NotFound),
            Err(e) => Err(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::ProfileName;

    fn profile(name: &str) -> Profile {
        Profile::new(ProfileName::parse(name).unwrap())
    }

    #[test]
    fn an_absent_folder_has_no_profiles() {
        let dir = tempfile::tempdir().unwrap();
        let store = FsProfileStore::new(dir.path().join("profiles"));
        assert!(store.load_all().unwrap().is_empty());
    }

    #[test]
    fn saves_loads_and_removes() {
        let dir = tempfile::tempdir().unwrap();
        let store = FsProfileStore::new(dir.path());
        let docs = profile("Docs");

        store.save(&docs).unwrap();
        assert_eq!(store.load_all().unwrap(), vec![docs.clone()]);

        store.remove(docs.id).unwrap();
        assert!(store.load_all().unwrap().is_empty());
    }

    #[test]
    fn removing_an_absent_profile_is_not_found() {
        let dir = tempfile::tempdir().unwrap();
        let store = FsProfileStore::new(dir.path());
        assert!(matches!(
            store.remove(ProfileId::new()),
            Err(ProfileError::NotFound)
        ));
    }

    #[test]
    fn a_broken_file_does_not_hide_the_rest() {
        let dir = tempfile::tempdir().unwrap();
        let store = FsProfileStore::new(dir.path());
        let docs = profile("Docs");
        store.save(&docs).unwrap();
        fs::write(dir.path().join("broken.json"), b"{").unwrap();
        fs::write(dir.path().join("notes.txt"), b"not a profile").unwrap();

        assert_eq!(store.load_all().unwrap(), vec![docs]);
    }

    #[test]
    fn the_file_keeps_its_format_version() {
        let dir = tempfile::tempdir().unwrap();
        let store = FsProfileStore::new(dir.path());
        let docs = profile("Docs");
        store.save(&docs).unwrap();

        let text = fs::read_to_string(dir.path().join(format!("{}.json", docs.id))).unwrap();
        assert!(text.contains("\"version\": 1"));
    }

    #[test]
    fn loads_one_profile_and_a_file_without_the_pair() {
        let dir = tempfile::tempdir().unwrap();
        let store = FsProfileStore::new(dir.path());
        let docs = profile("Docs");
        store.save(&docs).unwrap();
        assert_eq!(store.load(docs.id).unwrap(), docs);
        assert!(matches!(
            store.load(ProfileId::new()),
            Err(ProfileError::NotFound)
        ));

        // Written before the card: no `sync`
        let old = ProfileId::new();
        let text = format!(
            r#"{{ "version": 1, "id": "{old}", "name": "Old", "createdAt": "2026-11-20T00:00:00Z" }}"#
        );
        fs::write(dir.path().join(format!("{old}.json")), text).unwrap();
        assert_eq!(
            store.load(old).unwrap().sync,
            crate::profile::SyncPair::default()
        );
    }
}
