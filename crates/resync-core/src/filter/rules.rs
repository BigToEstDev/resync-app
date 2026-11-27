//! What one filter holds: the folders, the files and the masks of the names of files not synced.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// The rules of one filter. In the global filter the folders and the files are absolute paths, in the
/// filter of a pair - paths from its root; a mask is matched with the name of a file, wherever it is.
/// A missing list reads as empty.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FilterRules {
    pub folders: Vec<PathBuf>,
    pub files: Vec<PathBuf>,
    pub masks: Vec<String>,
}

impl FilterRules {
    /// How many rules there are, of every kind.
    pub fn len(&self) -> usize {
        self.folders.len() + self.files.len() + self.masks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_lists_read_as_empty() {
        let rules: FilterRules = serde_json::from_str(r#"{ "masks": ["*.tmp"] }"#).unwrap();
        assert_eq!(rules.masks, vec!["*.tmp".to_string()]);
        assert!(rules.folders.is_empty() && rules.files.is_empty());
        assert_eq!(rules.len(), 1);
        assert!(FilterRules::default().is_empty());
    }
}
