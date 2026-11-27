use std::fs;
use std::io;
use std::marker::PhantomData;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::store::{Record, Store};
use super::{Preset, Profile, ProfileError};
use crate::json_file;

#[derive(Serialize, Deserialize)]
struct RecordFile<T> {
    version: u32,
    #[serde(flatten)]
    record: T,
}

/// Records as files: `<dir>/<id>.json`, one per record.
pub struct FsStore<T> {
    dir: PathBuf,
    record: PhantomData<fn() -> T>,
}

pub type FsProfileStore = FsStore<Profile>;
pub type FsPresetStore = FsStore<Preset>;

impl<T: Record> FsStore<T> {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self {
            dir: dir.into(),
            record: PhantomData,
        }
    }

    fn path_of(&self, id: T::Id) -> PathBuf {
        self.dir.join(format!("{id}.json"))
    }
}

impl<T: Record> Store<T> for FsStore<T> {
    /// A file that cannot be read is skipped with a warning: one broken record must not hide the rest.
    fn load_all(&self) -> Result<Vec<T>, ProfileError> {
        let entries = match fs::read_dir(&self.dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e.into()),
        };

        let mut records = Vec::new();
        for entry in entries {
            let path = entry?.path();
            if path.extension().is_none_or(|ext| ext != "json") {
                continue;
            }
            match json_file::read::<RecordFile<T>>(&path) {
                Ok(Some(file)) => records.push(file.record),
                Ok(None) => {}
                Err(e) => log::warn!("skipping {}: {e}", path.display()),
            }
        }
        records.sort_by_key(|r| r.created_at());
        Ok(records)
    }

    fn load(&self, id: T::Id) -> Result<T, ProfileError> {
        json_file::read::<RecordFile<T>>(&self.path_of(id))?
            .map(|file| file.record)
            .ok_or(ProfileError::NotFound)
    }

    fn save(&self, record: &T) -> Result<(), ProfileError> {
        let file = RecordFile {
            version: T::FORMAT_VERSION,
            record: record.clone(),
        };
        json_file::write_atomic(&self.path_of(record.id()), &file)?;
        Ok(())
    }

    fn remove(&self, id: T::Id) -> Result<(), ProfileError> {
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
    use crate::profile::{PresetId, ProfileId, ProfileName};

    fn profile(name: &str) -> Profile {
        Profile::new(PresetId::new(), ProfileName::parse(name).unwrap())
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
    fn keeps_presets_too() {
        let dir = tempfile::tempdir().unwrap();
        let store = FsPresetStore::new(dir.path());
        let mut work = Preset::new(ProfileName::parse("Work").unwrap());
        work.tab_order = vec![ProfileId::new()];
        work.active_profile = Some(work.tab_order[0]);

        store.save(&work).unwrap();
        assert_eq!(store.load(work.id).unwrap(), work);
        assert_eq!(store.load_all().unwrap(), vec![work]);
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
        assert!(text.contains("\"version\": 3"));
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
        let preset = PresetId::new();
        let text = format!(
            r#"{{ "version": 2, "id": "{old}", "presetId": "{preset}", "name": "Old", "createdAt": "2026-11-20T00:00:00Z" }}"#
        );
        fs::write(dir.path().join(format!("{old}.json")), text).unwrap();
        assert_eq!(
            store.load(old).unwrap().sync,
            crate::profile::SyncPair::default()
        );
    }
}
