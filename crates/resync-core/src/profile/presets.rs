use super::store::Store;
use super::{Preset, PresetId, Profile, ProfileError, ProfileId, ProfileName, Profiles, arrange};
use crate::sync::DeletionMode;

/// The most presets the app keeps.
pub const MAX_PRESETS: usize = 12;

/// The presets and, in them, the profiles - with the rules of both: preset names are unique regardless
/// of the case, no more than `MAX_PRESETS`, at least one; a profile is created in a preset that exists,
/// and goes with its preset.
///
/// Not synchronized on its own: the caller keeps it behind one lock, so that a check and its save are one
/// step - for the presets and the profiles together.
pub struct Presets<P, S> {
    store: P,
    profiles: Profiles<S>,
}

impl<P: Store<Preset>, S: Store<Profile>> Presets<P, S> {
    pub fn new(store: P, profiles: Profiles<S>) -> Self {
        Self { store, profiles }
    }

    pub fn profiles(&self) -> &Profiles<S> {
        &self.profiles
    }

    /// Oldest first.
    pub fn list(&self) -> Result<Vec<Preset>, ProfileError> {
        self.store.load_all()
    }

    pub fn get(&self, id: PresetId) -> Result<Preset, ProfileError> {
        self.store.load(id)
    }

    pub fn create(&self, raw_name: &str) -> Result<Preset, ProfileError> {
        let name = ProfileName::parse(raw_name)?;
        let existing = self.store.load_all()?;
        if existing.len() >= MAX_PRESETS {
            return Err(ProfileError::LimitReached { max: MAX_PRESETS });
        }
        if existing.iter().any(|p| p.name.same_as(&name)) {
            return Err(ProfileError::DuplicateName);
        }

        let preset = Preset::new(name);
        self.store.save(&preset)?;
        Ok(preset)
    }

    /// A new name, unique as at `create`; the preset itself does not count, so only the case may change.
    pub fn rename(&self, id: PresetId, raw_name: &str) -> Result<Preset, ProfileError> {
        let name = ProfileName::parse(raw_name)?;
        let taken = self
            .store
            .load_all()?
            .iter()
            .any(|p| p.id != id && p.name.same_as(&name));
        if taken {
            return Err(ProfileError::DuplicateName);
        }

        self.change(id, |preset| preset.name = name)
    }

    /// The preset with its profiles; the last one stays. The profiles go first: a failure on the way
    /// leaves the preset with the rest of them, never profiles without a preset.
    pub fn delete(&self, id: PresetId) -> Result<(), ProfileError> {
        let all = self.store.load_all()?;
        if !all.iter().any(|p| p.id == id) {
            return Err(ProfileError::NotFound);
        }
        if all.len() <= 1 {
            return Err(ProfileError::LastPreset);
        }

        self.profiles.delete_all_in(id)?;
        self.store.remove(id)
    }

    /// The profiles of the preset in the order of its tabs.
    pub fn tabs(&self, id: PresetId) -> Result<Vec<Profile>, ProfileError> {
        let preset = self.store.load(id)?;
        Ok(arrange(self.profiles.list(id)?, &preset.tab_order))
    }

    /// A new profile in the preset; `deletion` - the mode of the settings, the profile's from now on.
    pub fn create_profile(
        &self,
        preset: PresetId,
        raw_name: &str,
        deletion: DeletionMode,
    ) -> Result<Profile, ProfileError> {
        self.store.load(preset)?;
        self.profiles.create(preset, raw_name, deletion)
    }

    /// Remembers the order of the tabs of the preset - the ids of its profiles.
    pub fn set_tab_order(
        &self,
        id: PresetId,
        order: Vec<ProfileId>,
    ) -> Result<Preset, ProfileError> {
        self.change(id, |preset| preset.tab_order = order)
    }

    /// Remembers the active tab of the preset; `None` when it has no tabs left.
    pub fn set_active_profile(
        &self,
        id: PresetId,
        profile: Option<ProfileId>,
    ) -> Result<Preset, ProfileError> {
        self.change(id, |preset| preset.active_profile = profile)
    }

    fn change(&self, id: PresetId, edit: impl FnOnce(&mut Preset)) -> Result<Preset, ProfileError> {
        let mut preset = self.store.load(id)?;
        edit(&mut preset);
        self.store.save(&preset)?;
        Ok(preset)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::store::MemoryStore;

    type TestPresets = Presets<MemoryStore<Preset>, MemoryStore<Profile>>;

    fn presets() -> TestPresets {
        Presets::new(
            MemoryStore::default(),
            Profiles::new(MemoryStore::default()),
        )
    }

    #[test]
    fn creates_and_lists() {
        let presets = presets();
        let work = presets.create(" Work ").unwrap();
        assert_eq!(work.name.as_str(), "Work");
        assert_eq!(presets.list().unwrap(), vec![work.clone()]);
        assert_eq!(presets.get(work.id).unwrap(), work);
    }

    #[test]
    fn a_name_is_unique_regardless_of_the_case() {
        let presets = presets();
        presets.create("Work").unwrap();
        assert!(matches!(
            presets.create("WORK"),
            Err(ProfileError::DuplicateName)
        ));
    }

    #[test]
    fn no_more_than_the_limit() {
        let presets = presets();
        for i in 0..MAX_PRESETS {
            presets.create(&format!("Preset {i}")).unwrap();
        }
        assert!(matches!(
            presets.create("One more"),
            Err(ProfileError::LimitReached { max: MAX_PRESETS })
        ));
    }

    #[test]
    fn renames_and_may_change_only_the_case() {
        let presets = presets();
        presets.create("Home").unwrap();
        let work = presets.create("work").unwrap();

        assert_eq!(
            presets.rename(work.id, "Work").unwrap().name.as_str(),
            "Work"
        );
        assert!(matches!(
            presets.rename(work.id, "HOME"),
            Err(ProfileError::DuplicateName)
        ));
        assert!(matches!(
            presets.rename(PresetId::new(), "Other"),
            Err(ProfileError::NotFound)
        ));
    }

    #[test]
    fn deletes_a_preset_with_its_profiles() {
        let presets = presets();
        let work = presets.create("Work").unwrap();
        let home = presets.create("Home").unwrap();
        presets
            .create_profile(work.id, "Docs", DeletionMode::Trash)
            .unwrap();
        let music = presets
            .create_profile(home.id, "Music", DeletionMode::Trash)
            .unwrap();

        presets.delete(work.id).unwrap();

        assert_eq!(presets.list().unwrap(), vec![home.clone()]);
        assert!(presets.profiles().list(work.id).unwrap().is_empty());
        assert_eq!(presets.profiles().list(home.id).unwrap(), vec![music]);
    }

    #[test]
    fn the_last_preset_stays() {
        let presets = presets();
        let work = presets.create("Work").unwrap();
        presets
            .create_profile(work.id, "Docs", DeletionMode::Trash)
            .unwrap();

        assert!(matches!(
            presets.delete(work.id),
            Err(ProfileError::LastPreset)
        ));
        assert_eq!(presets.profiles().list(work.id).unwrap().len(), 1);
        assert!(matches!(
            presets.delete(PresetId::new()),
            Err(ProfileError::NotFound)
        ));
    }

    #[test]
    fn a_profile_is_created_only_in_a_preset_that_exists() {
        let presets = presets();
        assert!(matches!(
            presets.create_profile(PresetId::new(), "Docs", DeletionMode::Trash),
            Err(ProfileError::NotFound)
        ));
    }

    #[test]
    fn the_tabs_follow_the_order_of_the_preset() {
        let presets = presets();
        let work = presets.create("Work").unwrap();
        let a = presets
            .create_profile(work.id, "A", DeletionMode::Trash)
            .unwrap();
        let b = presets
            .create_profile(work.id, "B", DeletionMode::Trash)
            .unwrap();

        presets.set_tab_order(work.id, vec![b.id, a.id]).unwrap();
        let active = presets.set_active_profile(work.id, Some(b.id)).unwrap();

        assert_eq!(presets.tabs(work.id).unwrap(), vec![b.clone(), a]);
        assert_eq!(active.active_profile, Some(b.id));
    }
}
