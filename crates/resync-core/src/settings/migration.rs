//! Brings the settings file of an older version to the current one:
//!
//! - 1 → 2 - the filter, a list of folders, becomes the rules (folders, files, masks).

use std::io;
use std::path::Path;

use serde_json::Value;

use crate::filter::folders_to_rules;
use crate::json_file;

/// The version a file without one is of.
const FIRST_VERSION: u64 = 1;

/// Migrates the file at `path` to `current`. No file, a newer or the current version - nothing is done;
/// a file that is not an object is left to `load`, which reads it as the defaults.
pub(super) fn migrate(path: &Path, current: u32) -> io::Result<()> {
    let Some(Value::Object(mut file)) = json_file::read::<Value>(path)? else {
        return Ok(());
    };
    let version = file
        .get("version")
        .and_then(Value::as_u64)
        .unwrap_or(FIRST_VERSION);
    if version >= u64::from(current) {
        return Ok(());
    }

    if version < 2 {
        folders_to_rules(&mut file);
    }
    file.insert("version".into(), Value::from(current));
    json_file::write_atomic(path, &file)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;
    use crate::filter::FilterRules;
    use crate::settings::{FsSettingsStore, ThemeMode};

    #[test]
    fn the_folders_of_version_1_become_the_folders_of_the_rules() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        fs::write(
            &path,
            br#"{ "version": 1, "theme": "light", "filter": ["/data/cache"] }"#,
        )
        .unwrap();

        let store = FsSettingsStore::new(&path);
        store.migrate();

        let settings = store.load();
        assert_eq!(settings.theme, ThemeMode::Light);
        assert_eq!(
            settings.filter,
            FilterRules {
                folders: vec![PathBuf::from("/data/cache")],
                ..FilterRules::default()
            }
        );
        assert!(
            fs::read_to_string(&path)
                .unwrap()
                .contains("\"version\": 2")
        );
    }

    #[test]
    fn no_file_a_current_or_a_broken_one_is_left_as_it_is() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        migrate(&path, 2).unwrap();
        assert!(!path.exists());

        let current = r#"{ "version": 2, "filter": { "folders": ["/data/cache"] } }"#;
        fs::write(&path, current).unwrap();
        migrate(&path, 2).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), current);

        fs::write(&path, "{").unwrap();
        assert!(migrate(&path, 2).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "{");
    }
}
