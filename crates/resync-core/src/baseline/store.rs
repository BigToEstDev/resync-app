use std::fs;
use std::io;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::Baseline;
use crate::diff::Roots;
use crate::json_file;
use crate::profile::{ProfileId, SyncDirection, SyncPair};

/// The version of the file of a baseline; a file of another one is not read - the next sync goes as the
/// first one and writes it anew.
pub const FORMAT_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct BaselineFile {
    version: u32,
    #[serde(flatten)]
    baseline: Baseline,
}

/// The baselines of the profiles: `<dir>/<profile id>.json`.
pub struct BaselineStore {
    dir: PathBuf,
}

impl BaselineStore {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    fn path_of(&self, id: ProfileId) -> PathBuf {
        self.dir.join(format!("{id}.json"))
    }

    /// The baseline of a profile's pair `roots`. `None` - there is none yet, it is of other folders, of
    /// another version, or cannot be read (logged): the sync goes as the first one, which deletes nothing.
    pub fn load(&self, id: ProfileId, roots: &Roots) -> Option<Baseline> {
        let path = self.path_of(id);
        let file = match json_file::read::<BaselineFile>(&path) {
            Ok(file) => file?,
            Err(e) => {
                log::warn!("the baseline {} is not read: {e}", path.display());
                return None;
            }
        };
        if file.version != FORMAT_VERSION {
            log::warn!(
                "the baseline {} is of the version {}, not {FORMAT_VERSION}: not read",
                path.display(),
                file.version
            );
            return None;
        }
        file.baseline.is_of(roots).then_some(file.baseline)
    }

    /// The baseline a diff of the profile's `pair` is built with: two ways, both folders chosen - see
    /// [`Self::load`]; one way - none.
    pub fn for_pair(&self, id: ProfileId, pair: &SyncPair) -> Option<Baseline> {
        match pair.direction {
            SyncDirection::OneWay => None,
            SyncDirection::TwoWay => self.load(id, &pair.roots()?),
        }
    }

    pub fn save(&self, id: ProfileId, baseline: &Baseline) -> io::Result<()> {
        let file = BaselineFile {
            version: FORMAT_VERSION,
            baseline: baseline.clone(),
        };
        json_file::write_atomic(&self.path_of(id), &file)
    }

    /// Forgets the baseline of a profile - there may be none.
    pub fn remove(&self, id: ProfileId) -> io::Result<()> {
        match fs::remove_file(self.path_of(id)) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use super::*;
    use crate::baseline::{BaseDir, BaseEntry};

    fn roots() -> Roots {
        Roots {
            source: "/data/docs".into(),
            destination: "/backup/docs".into(),
        }
    }

    fn baseline() -> Baseline {
        let mut root = BaseDir::default();
        root.insert(OsStr::new("cache"), BaseEntry::Folder(BaseDir::default()));
        Baseline::new(&roots(), root)
    }

    #[test]
    fn saves_loads_and_removes() {
        let dir = tempfile::tempdir().unwrap();
        let store = BaselineStore::new(dir.path().join("baselines"));
        let id = ProfileId::new();

        assert_eq!(store.load(id, &roots()), None);
        store.save(id, &baseline()).unwrap();
        assert_eq!(store.load(id, &roots()), Some(baseline()));

        store.remove(id).unwrap();
        assert_eq!(store.load(id, &roots()), None);
        // Nothing to remove is not an error
        store.remove(id).unwrap();
    }

    #[test]
    fn a_pair_has_its_baseline_only_two_ways() {
        let dir = tempfile::tempdir().unwrap();
        let store = BaselineStore::new(dir.path());
        let id = ProfileId::new();
        store.save(id, &baseline()).unwrap();

        let pair = SyncPair {
            source: Some(roots().source),
            destination: Some(roots().destination),
            direction: SyncDirection::TwoWay,
            ..SyncPair::default()
        };
        assert_eq!(store.for_pair(id, &pair), Some(baseline()));
        let one_way = SyncPair {
            direction: SyncDirection::OneWay,
            ..pair.clone()
        };
        assert_eq!(store.for_pair(id, &one_way), None);
        let unchosen = SyncPair {
            source: None,
            ..pair
        };
        assert_eq!(store.for_pair(id, &unchosen), None);
    }

    #[test]
    fn a_baseline_of_other_folders_is_not_loaded() {
        let dir = tempfile::tempdir().unwrap();
        let store = BaselineStore::new(dir.path());
        let id = ProfileId::new();
        store.save(id, &baseline()).unwrap();

        let moved = Roots {
            destination: "/backup/moved".into(),
            ..roots()
        };
        assert_eq!(store.load(id, &moved), None);
    }

    #[test]
    fn a_broken_file_or_another_version_is_not_loaded() {
        let dir = tempfile::tempdir().unwrap();
        let store = BaselineStore::new(dir.path());
        let id = ProfileId::new();

        fs::write(store.path_of(id), b"{").unwrap();
        assert_eq!(store.load(id, &roots()), None);

        store.save(id, &baseline()).unwrap();
        let text = fs::read_to_string(store.path_of(id)).unwrap();
        let newer = text.replace(
            &format!("\"version\": {FORMAT_VERSION}"),
            &format!("\"version\": {}", FORMAT_VERSION + 1),
        );
        assert_ne!(text, newer);
        fs::write(store.path_of(id), newer).unwrap();
        assert_eq!(store.load(id, &roots()), None);
    }
}
