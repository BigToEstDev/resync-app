use std::fs;
use std::io;
use std::path::Path;

use serde_json::Value;

use super::store::{Record, Store};
use super::{DEFAULT_PRESET_NAME, Preset, PresetId, Profile, ProfileError, ProfileName};
use crate::json_file;
use crate::session::FsSessionStore;

/// Brings the data of an older version to the current one; run at the start, before anything reads it.
/// Each part is checked anew every time, so a start that stopped half way is finished by the next one.
///
/// - no preset - the `Default` one is made, with the tabs the session kept before the presets;
/// - a profile without a preset (a file of version 1) - goes to the active preset, or the first one;
/// - the session points to no preset - it gets that one.
pub fn migrate(
    profiles_dir: &Path,
    presets: &impl Store<Preset>,
    session: &FsSessionStore,
) -> Result<(), ProfileError> {
    let mut all = presets.load_all()?;
    if all.is_empty() {
        let legacy = session.load_legacy_tabs();
        let mut preset = Preset::new(
            ProfileName::parse(DEFAULT_PRESET_NAME).expect("the default name is valid"),
        );
        preset.tab_order = legacy.tab_order;
        preset.active_profile = legacy.active_profile;
        presets.save(&preset)?;
        all.push(preset);
    }

    let mut current = session.load();
    let target = current
        .active_preset
        .filter(|id| all.iter().any(|p| p.id == *id))
        .unwrap_or(all[0].id);

    give_a_preset(profiles_dir, target)?;

    if current.active_preset != Some(target) {
        current.active_preset = Some(target);
        session.save(&current)?;
    }
    Ok(())
}

/// Puts every profile file without a preset into `preset`. A file that cannot be read or written is
/// left as it is with a warning: one broken profile must not stop the start.
fn give_a_preset(profiles_dir: &Path, preset: PresetId) -> Result<(), ProfileError> {
    let entries = match fs::read_dir(profiles_dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e.into()),
    };

    for entry in entries {
        let path = entry?.path();
        if path.extension().is_none_or(|ext| ext != "json") {
            continue;
        }
        let Ok(Some(Value::Object(mut file))) = json_file::read::<Value>(&path) else {
            continue;
        };
        if file.contains_key("presetId") {
            continue;
        }

        file.insert("presetId".into(), Value::String(preset.to_string()));
        file.insert("version".into(), Value::from(Profile::FORMAT_VERSION));
        if let Err(e) = json_file::write_atomic(&path, &file) {
            log::warn!("the profile {} keeps no preset: {e}", path.display());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::profile::{FsPresetStore, FsProfileStore, ProfileId};
    use crate::session::Session;

    /// The data folder of the app, as `src-tauri` lays it out.
    struct Data {
        _dir: tempfile::TempDir,
        profiles_dir: PathBuf,
        session_path: PathBuf,
        presets: FsPresetStore,
        session: FsSessionStore,
    }

    impl Data {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let profiles_dir = dir.path().join("profiles");
            let session_path = dir.path().join("session.json");
            Self {
                presets: FsPresetStore::new(dir.path().join("presets")),
                session: FsSessionStore::new(&session_path),
                profiles_dir,
                session_path,
                _dir: dir,
            }
        }

        fn migrate(&self) {
            migrate(&self.profiles_dir, &self.presets, &self.session).unwrap();
        }

        /// A profile as the version before the presets wrote it.
        fn write_old_profile(&self, name: &str) -> ProfileId {
            let id = ProfileId::new();
            fs::create_dir_all(&self.profiles_dir).unwrap();
            fs::write(
                self.profiles_dir.join(format!("{id}.json")),
                format!(
                    r#"{{ "version": 1, "id": "{id}", "name": "{name}", "createdAt": "2026-11-20T00:00:00Z" }}"#
                ),
            )
            .unwrap();
            id
        }

        fn profiles(&self) -> Vec<Profile> {
            FsProfileStore::new(&self.profiles_dir).load_all().unwrap()
        }
    }

    #[test]
    fn a_first_start_gets_the_default_preset() {
        let data = Data::new();
        data.migrate();

        let presets = data.presets.load_all().unwrap();
        assert_eq!(presets.len(), 1);
        assert_eq!(presets[0].name.as_str(), DEFAULT_PRESET_NAME);
        assert_eq!(
            data.session.load(),
            Session {
                active_preset: Some(presets[0].id)
            }
        );
    }

    #[test]
    fn the_profiles_and_tabs_of_an_older_version_go_to_the_default_preset() {
        let data = Data::new();
        let a = data.write_old_profile("A");
        let b = data.write_old_profile("B");
        fs::write(
            &data.session_path,
            format!(r#"{{ "activeProfile": "{b}", "tabOrder": ["{b}", "{a}"] }}"#),
        )
        .unwrap();

        data.migrate();

        let preset = &data.presets.load_all().unwrap()[0];
        assert_eq!(preset.tab_order, vec![b, a]);
        assert_eq!(preset.active_profile, Some(b));
        let profiles = data.profiles();
        assert_eq!(profiles.len(), 2);
        assert!(profiles.iter().all(|p| p.preset_id == preset.id));

        let text = fs::read_to_string(data.profiles_dir.join(format!("{a}.json"))).unwrap();
        assert!(text.contains("\"version\": 2"));
        let session = fs::read_to_string(&data.session_path).unwrap();
        assert!(!session.contains("tabOrder"));
    }

    #[test]
    fn a_second_start_changes_nothing() {
        let data = Data::new();
        data.write_old_profile("A");
        data.migrate();
        let presets = data.presets.load_all().unwrap();
        let profiles = data.profiles();

        data.migrate();

        assert_eq!(data.presets.load_all().unwrap(), presets);
        assert_eq!(data.profiles(), profiles);
    }

    #[test]
    fn a_start_stopped_half_way_is_finished() {
        let data = Data::new();
        // The preset is made, the profile is not moved yet
        let work = Preset::new(ProfileName::parse("Work").unwrap());
        data.presets.save(&work).unwrap();
        data.write_old_profile("A");

        data.migrate();

        assert_eq!(data.presets.load_all().unwrap(), vec![work.clone()]);
        assert_eq!(data.profiles()[0].preset_id, work.id);
        assert_eq!(data.session.load().active_preset, Some(work.id));
    }

    #[test]
    fn a_session_pointing_to_a_deleted_preset_gets_the_first() {
        let data = Data::new();
        let work = Preset::new(ProfileName::parse("Work").unwrap());
        data.presets.save(&work).unwrap();
        data.session
            .save(&Session {
                active_preset: Some(PresetId::new()),
            })
            .unwrap();

        data.migrate();

        assert_eq!(data.session.load().active_preset, Some(work.id));
    }
}
