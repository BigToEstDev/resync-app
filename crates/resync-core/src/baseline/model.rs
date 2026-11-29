use std::collections::{BTreeMap, HashMap};
use std::ffi::{OsStr, OsString};
use std::path::PathBuf;

use serde::de::Deserializer;
use serde::ser::{SerializeMap, Serializer};
use serde::{Deserialize, Serialize};

use crate::diff::{Action, DiffTree, FileMeta, NodeId, NodeKind, Roots, Side};
use crate::fs_name::{name_key, path_key};

/// What both folders of a pair held alike after the last sync, from the root of the pair.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Baseline {
    /// The folders it was taken of: of other folders it says nothing.
    pub source: PathBuf,
    pub destination: PathBuf,
    pub root: BaseDir,
}

impl Baseline {
    pub fn new(roots: &Roots, root: BaseDir) -> Self {
        Self {
            source: roots.source.clone(),
            destination: roots.destination.clone(),
            root,
        }
    }

    /// Whether it was taken of these folders - compared as the file system tells names apart.
    pub fn is_of(&self, roots: &Roots) -> bool {
        path_key(&self.source) == path_key(&roots.source)
            && path_key(&self.destination) == path_key(&roots.destination)
    }

    /// What a diff shows alike on both sides: its unchanged files and folders.
    pub fn of_tree(tree: &DiffTree) -> Self {
        Self::new(tree.roots(), unchanged_in(tree, NodeId::ROOT))
    }
}

fn unchanged_in(tree: &DiffTree, folder: NodeId) -> BaseDir {
    let nodes = tree.nodes();
    let mut dir = BaseDir::default();
    for &id in &nodes[folder.index()].children {
        let node = &nodes[id.index()];
        if node.action != Action::Unchanged {
            continue;
        }
        let entry = match (node.kind, node.source, node.destination) {
            (NodeKind::File, Some(source), Some(destination)) => BaseEntry::File(BaseFile {
                source,
                destination,
            }),
            (NodeKind::Folder, _, _) => BaseEntry::Folder(unchanged_in(tree, id)),
            _ => continue,
        };
        dir.insert(&node.os_name, entry);
    }
    dir
}

/// A file or a folder as both sides had it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BaseEntry {
    File(BaseFile),
    Folder(BaseDir),
}

/// One file on both sides: alike, though the times may differ within the comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BaseFile {
    pub source: FileMeta,
    pub destination: FileMeta,
}

impl BaseFile {
    pub fn on(&self, side: Side) -> FileMeta {
        match side {
            Side::Source => self.source,
            Side::Destination => self.destination,
        }
    }
}

/// The content of a folder, by [`name_key`] - matched with a scan as the file system does. Kept as an
/// object of names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BaseDir {
    entries: HashMap<OsString, Named>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Named {
    name: String,
    entry: BaseEntry,
}

impl BaseDir {
    pub fn get(&self, name: &OsStr) -> Option<&BaseEntry> {
        self.entries.get(&name_key(name)).map(|named| &named.entry)
    }

    /// Keeps `entry` under `name`, in place of one of the same key. A name that is not valid Unicode is
    /// not kept - `false`: without a baseline the entry goes as at the first sync, nothing is deleted.
    pub fn insert(&mut self, name: &OsStr, entry: BaseEntry) -> bool {
        let Some(text) = name.to_str() else {
            return false;
        };
        let named = Named {
            name: text.to_owned(),
            entry,
        };
        self.entries.insert(name_key(name), named);
        true
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl Serialize for BaseDir {
    /// By name, in order - the same content is the same file.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let sorted: BTreeMap<&str, &BaseEntry> = self
            .entries
            .values()
            .map(|named| (named.name.as_str(), &named.entry))
            .collect();
        let mut map = serializer.serialize_map(Some(sorted.len()))?;
        for (name, entry) in sorted {
            map.serialize_entry(name, entry)?;
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for BaseDir {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let named = BTreeMap::<String, BaseEntry>::deserialize(deserializer)?;
        let mut dir = Self::default();
        for (name, entry) in named {
            dir.insert(OsStr::new(&name), entry);
        }
        Ok(dir)
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, SystemTime};

    use super::*;

    fn meta(size: u64) -> FileMeta {
        FileMeta {
            size,
            modified: Some(SystemTime::UNIX_EPOCH + Duration::from_millis(1_700_000_000_123)),
        }
    }

    fn file(size: u64) -> BaseEntry {
        BaseEntry::File(BaseFile {
            source: meta(size),
            destination: meta(size),
        })
    }

    #[test]
    fn reads_back_what_it_writes() {
        let mut docs = BaseDir::default();
        docs.insert(OsStr::new("a.txt"), file(1));
        let mut root = BaseDir::default();
        root.insert(OsStr::new("docs"), BaseEntry::Folder(docs));
        root.insert(OsStr::new("b.txt"), file(2));
        let baseline = Baseline {
            source: "/data".into(),
            destination: "/backup".into(),
            root,
        };

        let json = serde_json::to_string(&baseline).unwrap();
        assert_eq!(serde_json::from_str::<Baseline>(&json).unwrap(), baseline);
    }

    #[test]
    fn an_entry_is_found_as_the_file_system_tells_names_apart() {
        let mut dir = BaseDir::default();
        dir.insert(OsStr::new("Notes.txt"), file(1));
        assert!(dir.get(OsStr::new("Notes.txt")).is_some());
        assert_eq!(
            dir.get(OsStr::new("notes.txt")).is_some(),
            crate::fs_name::CASE_INSENSITIVE
        );
    }

    #[test]
    fn is_of_the_folders_it_was_taken_of() {
        let baseline = Baseline {
            source: "/data/./docs".into(),
            destination: "/backup/docs/".into(),
            root: BaseDir::default(),
        };
        let roots = |source: &str, destination: &str| Roots {
            source: source.into(),
            destination: destination.into(),
        };
        assert!(baseline.is_of(&roots("/data/docs", "/backup/docs")));
        assert!(!baseline.is_of(&roots("/data/docs", "/backup/other")));
        assert!(!baseline.is_of(&roots("/backup/docs", "/data/docs")));
    }

    #[cfg(unix)]
    #[test]
    fn a_name_not_valid_unicode_is_not_kept() {
        use std::os::unix::ffi::OsStrExt;

        let mut dir = BaseDir::default();
        assert!(!dir.insert(OsStr::from_bytes(b"bad\xff"), file(1)));
        assert!(dir.is_empty());
    }
}
