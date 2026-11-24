use super::store::Store;
use super::{PresetId, Profile, ProfileError, ProfileId, ProfileName, SyncPair};

/// The most profiles - open tabs - one preset keeps.
pub const MAX_PROFILES: usize = 16;

/// The profiles with their rules, each within its preset: names are unique there regardless of the case,
/// no more than `MAX_PROFILES` there. The same name may be in another preset.
///
/// Not synchronized on its own: the caller keeps it behind one lock, so that the checks of `create` and
/// the save are one step. A profile is created in a preset that exists through `Presets`.
pub struct Profiles<S> {
    store: S,
}

impl<S: Store<Profile>> Profiles<S> {
    pub fn new(store: S) -> Self {
        Self { store }
    }

    /// The profiles of `preset`, oldest first.
    pub fn list(&self, preset: PresetId) -> Result<Vec<Profile>, ProfileError> {
        let mut profiles = self.store.load_all()?;
        profiles.retain(|p| p.preset_id == preset);
        Ok(profiles)
    }

    pub(super) fn create(&self, preset: PresetId, raw_name: &str) -> Result<Profile, ProfileError> {
        let name = ProfileName::parse(raw_name)?;
        let existing = self.list(preset)?;
        if existing.len() >= MAX_PROFILES {
            return Err(ProfileError::LimitReached { max: MAX_PROFILES });
        }
        if existing.iter().any(|p| p.name.same_as(&name)) {
            return Err(ProfileError::DuplicateName);
        }

        let profile = Profile::new(preset, name);
        self.store.save(&profile)?;
        Ok(profile)
    }

    pub fn get(&self, id: ProfileId) -> Result<Profile, ProfileError> {
        self.store.load(id)
    }

    /// Gives a profile a new name, unique in its preset as at `create`; the profile itself does not
    /// count, so only the case may change ("docs" to "Docs").
    pub fn rename(&self, id: ProfileId, raw_name: &str) -> Result<Profile, ProfileError> {
        let name = ProfileName::parse(raw_name)?;
        let mut profile = self.store.load(id)?;
        let taken = self
            .list(profile.preset_id)?
            .iter()
            .any(|p| p.id != id && p.name.same_as(&name));
        if taken {
            return Err(ProfileError::DuplicateName);
        }

        profile.name = name;
        self.store.save(&profile)?;
        Ok(profile)
    }

    /// Replaces the folders, the direction and how the sync goes of a profile; a pair that may not be synced is not saved.
    pub fn update_sync(&self, id: ProfileId, sync: SyncPair) -> Result<Profile, ProfileError> {
        sync.validate()?;
        let mut profile = self.store.load(id)?;
        profile.sync = sync;
        self.store.save(&profile)?;
        Ok(profile)
    }

    pub fn delete(&self, id: ProfileId) -> Result<(), ProfileError> {
        self.store.remove(id)
    }

    /// Every profile of `preset` - the preset is being deleted. Stops at the first that is not removed:
    /// the preset stays then, with the rest of them.
    pub(super) fn delete_all_in(&self, preset: PresetId) -> Result<(), ProfileError> {
        for profile in self.list(preset)? {
            match self.store.remove(profile.id) {
                Ok(()) | Err(ProfileError::NotFound) => {}
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::store::MemoryStore;

    fn profiles() -> Profiles<MemoryStore<Profile>> {
        Profiles::new(MemoryStore::default())
    }

    #[test]
    fn creates_lists_and_deletes() {
        let profiles = profiles();
        let preset = PresetId::new();
        let docs = profiles.create(preset, " Docs ").unwrap();
        assert_eq!(docs.name.as_str(), "Docs");
        assert_eq!(docs.preset_id, preset);
        assert_eq!(profiles.list(preset).unwrap(), vec![docs.clone()]);

        profiles.delete(docs.id).unwrap();
        assert!(profiles.list(preset).unwrap().is_empty());
    }

    #[test]
    fn lists_only_the_profiles_of_the_preset() {
        let profiles = profiles();
        let (work, home) = (PresetId::new(), PresetId::new());
        let docs = profiles.create(work, "Docs").unwrap();
        profiles.create(home, "Photos").unwrap();

        assert_eq!(profiles.list(work).unwrap(), vec![docs]);
    }

    #[test]
    fn a_name_is_unique_in_its_preset_regardless_of_the_case() {
        let profiles = profiles();
        let (work, home) = (PresetId::new(), PresetId::new());
        profiles.create(work, "Docs").unwrap();
        assert!(matches!(
            profiles.create(work, "DOCS"),
            Err(ProfileError::DuplicateName)
        ));
        assert!(profiles.create(home, "Docs").is_ok());
    }

    #[test]
    fn no_more_than_the_limit_in_a_preset() {
        let profiles = profiles();
        let (work, home) = (PresetId::new(), PresetId::new());
        for i in 0..MAX_PROFILES {
            profiles.create(work, &format!("Profile {i}")).unwrap();
        }
        assert!(matches!(
            profiles.create(work, "One more"),
            Err(ProfileError::LimitReached { max: MAX_PROFILES })
        ));
        assert!(profiles.create(home, "One more").is_ok());
    }

    #[test]
    fn an_invalid_name_is_not_saved() {
        let profiles = profiles();
        let preset = PresetId::new();
        assert!(matches!(
            profiles.create(preset, ""),
            Err(ProfileError::EmptyName)
        ));
        assert!(profiles.list(preset).unwrap().is_empty());
    }

    #[test]
    fn renames_a_profile() {
        let profiles = profiles();
        let preset = PresetId::new();
        let docs = profiles.create(preset, "Docs").unwrap();

        let renamed = profiles.rename(docs.id, " Papers ").unwrap();

        assert_eq!(renamed.name.as_str(), "Papers");
        assert_eq!(profiles.get(docs.id).unwrap().name.as_str(), "Papers");
        assert_eq!(profiles.list(preset).unwrap().len(), 1);
    }

    #[test]
    fn a_rename_may_change_only_the_case() {
        let profiles = profiles();
        let docs = profiles.create(PresetId::new(), "docs").unwrap();
        assert_eq!(
            profiles.rename(docs.id, "Docs").unwrap().name.as_str(),
            "Docs"
        );
    }

    #[test]
    fn a_rename_to_the_name_of_another_profile_of_the_preset_is_refused() {
        let profiles = profiles();
        let (work, home) = (PresetId::new(), PresetId::new());
        profiles.create(work, "Docs").unwrap();
        profiles.create(home, "Music").unwrap();
        let photos = profiles.create(work, "Photos").unwrap();

        assert!(matches!(
            profiles.rename(photos.id, "DOCS"),
            Err(ProfileError::DuplicateName)
        ));
        assert_eq!(profiles.get(photos.id).unwrap().name.as_str(), "Photos");
        assert!(profiles.rename(photos.id, "Music").is_ok());
    }

    #[test]
    fn a_rename_to_an_invalid_name_is_refused() {
        let profiles = profiles();
        let docs = profiles.create(PresetId::new(), "Docs").unwrap();
        assert!(matches!(
            profiles.rename(docs.id, "  "),
            Err(ProfileError::EmptyName)
        ));
    }

    #[test]
    fn renaming_an_absent_profile_is_not_found() {
        assert!(matches!(
            profiles().rename(ProfileId::new(), "Docs"),
            Err(ProfileError::NotFound)
        ));
    }

    #[test]
    fn deletes_every_profile_of_a_preset() {
        let profiles = profiles();
        let (work, home) = (PresetId::new(), PresetId::new());
        profiles.create(work, "Docs").unwrap();
        profiles.create(work, "Photos").unwrap();
        let music = profiles.create(home, "Music").unwrap();

        profiles.delete_all_in(work).unwrap();

        assert!(profiles.list(work).unwrap().is_empty());
        assert_eq!(profiles.list(home).unwrap(), vec![music]);
    }

    #[test]
    fn updates_the_folders_and_the_direction() {
        let profiles = profiles();
        let preset = PresetId::new();
        let docs = profiles.create(preset, "Docs").unwrap();
        let sync = SyncPair {
            source: Some("/data/docs".into()),
            destination: Some("/backup/docs".into()),
            direction: crate::profile::SyncDirection::TwoWay,
            show_diff: false,
        };

        let updated = profiles.update_sync(docs.id, sync.clone()).unwrap();

        assert_eq!(updated.sync, sync);
        assert_eq!(profiles.get(docs.id).unwrap().sync, sync);
        assert_eq!(profiles.list(preset).unwrap().len(), 1);
    }

    #[test]
    fn a_pair_that_may_not_be_synced_is_not_saved() {
        let profiles = profiles();
        let docs = profiles.create(PresetId::new(), "Docs").unwrap();
        let nested = SyncPair {
            source: Some("/data".into()),
            destination: Some("/data/docs".into()),
            ..SyncPair::default()
        };

        assert!(matches!(
            profiles.update_sync(docs.id, nested),
            Err(ProfileError::NestedPath)
        ));
        assert_eq!(profiles.get(docs.id).unwrap().sync, SyncPair::default());
    }

    #[test]
    fn updating_an_absent_profile_is_not_found() {
        assert!(matches!(
            profiles().update_sync(ProfileId::new(), SyncPair::default()),
            Err(ProfileError::NotFound)
        ));
    }
}
