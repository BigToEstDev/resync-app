use super::{Profile, ProfileError, ProfileId, ProfileName, ProfileStore, SyncPair};

/// The most profiles - open tabs - the app keeps.
pub const MAX_PROFILES: usize = 16;

/// The profiles with their rules: names are unique regardless of the case, no more than `MAX_PROFILES`.
///
/// Not synchronized on its own: the caller keeps it behind one lock, so that the checks of `create` and
/// the save are one step.
pub struct Profiles<S> {
    store: S,
}

impl<S: ProfileStore> Profiles<S> {
    pub fn new(store: S) -> Self {
        Self { store }
    }

    /// Oldest first - the order of the tabs.
    pub fn list(&self) -> Result<Vec<Profile>, ProfileError> {
        self.store.load_all()
    }

    pub fn create(&self, raw_name: &str) -> Result<Profile, ProfileError> {
        let name = ProfileName::parse(raw_name)?;
        let existing = self.store.load_all()?;
        if existing.len() >= MAX_PROFILES {
            return Err(ProfileError::LimitReached { max: MAX_PROFILES });
        }
        if existing.iter().any(|p| p.name.same_as(&name)) {
            return Err(ProfileError::DuplicateName);
        }

        let profile = Profile::new(name);
        self.store.save(&profile)?;
        Ok(profile)
    }

    pub fn get(&self, id: ProfileId) -> Result<Profile, ProfileError> {
        self.store.load(id)
    }

    /// Gives a profile a new name, unique as at `create`; the profile itself does not count, so only
    /// the case may change ("docs" to "Docs").
    pub fn rename(&self, id: ProfileId, raw_name: &str) -> Result<Profile, ProfileError> {
        let name = ProfileName::parse(raw_name)?;
        let existing = self.store.load_all()?;
        if existing.iter().any(|p| p.id != id && p.name.same_as(&name)) {
            return Err(ProfileError::DuplicateName);
        }

        let mut profile = self.store.load(id)?;
        profile.name = name;
        self.store.save(&profile)?;
        Ok(profile)
    }

    /// Replaces the folders and the direction of a profile; a pair that may not be synced is not saved.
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
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    /// The store in memory: the rules are tested apart from the files.
    #[derive(Default)]
    struct MemoryStore(RefCell<Vec<Profile>>);

    impl ProfileStore for MemoryStore {
        fn load_all(&self) -> Result<Vec<Profile>, ProfileError> {
            Ok(self.0.borrow().clone())
        }

        fn load(&self, id: ProfileId) -> Result<Profile, ProfileError> {
            self.0
                .borrow()
                .iter()
                .find(|p| p.id == id)
                .cloned()
                .ok_or(ProfileError::NotFound)
        }

        fn save(&self, profile: &Profile) -> Result<(), ProfileError> {
            let mut profiles = self.0.borrow_mut();
            match profiles.iter_mut().find(|p| p.id == profile.id) {
                Some(existing) => *existing = profile.clone(),
                None => profiles.push(profile.clone()),
            }
            Ok(())
        }

        fn remove(&self, id: ProfileId) -> Result<(), ProfileError> {
            let mut profiles = self.0.borrow_mut();
            let before = profiles.len();
            profiles.retain(|p| p.id != id);
            if profiles.len() == before {
                return Err(ProfileError::NotFound);
            }
            Ok(())
        }
    }

    fn profiles() -> Profiles<MemoryStore> {
        Profiles::new(MemoryStore::default())
    }

    #[test]
    fn creates_lists_and_deletes() {
        let profiles = profiles();
        let docs = profiles.create(" Docs ").unwrap();
        assert_eq!(docs.name.as_str(), "Docs");
        assert_eq!(profiles.list().unwrap(), vec![docs.clone()]);

        profiles.delete(docs.id).unwrap();
        assert!(profiles.list().unwrap().is_empty());
    }

    #[test]
    fn a_name_is_unique_regardless_of_the_case() {
        let profiles = profiles();
        profiles.create("Docs").unwrap();
        assert!(matches!(
            profiles.create("DOCS"),
            Err(ProfileError::DuplicateName)
        ));
    }

    #[test]
    fn no_more_than_the_limit() {
        let profiles = profiles();
        for i in 0..MAX_PROFILES {
            profiles.create(&format!("Profile {i}")).unwrap();
        }
        assert!(matches!(
            profiles.create("One more"),
            Err(ProfileError::LimitReached { max: MAX_PROFILES })
        ));
    }

    #[test]
    fn an_invalid_name_is_not_saved() {
        let profiles = profiles();
        assert!(matches!(profiles.create(""), Err(ProfileError::EmptyName)));
        assert!(profiles.list().unwrap().is_empty());
    }

    #[test]
    fn renames_a_profile() {
        let profiles = profiles();
        let docs = profiles.create("Docs").unwrap();

        let renamed = profiles.rename(docs.id, " Papers ").unwrap();

        assert_eq!(renamed.name.as_str(), "Papers");
        assert_eq!(profiles.get(docs.id).unwrap().name.as_str(), "Papers");
        assert_eq!(profiles.list().unwrap().len(), 1);
    }

    #[test]
    fn a_rename_may_change_only_the_case() {
        let profiles = profiles();
        let docs = profiles.create("docs").unwrap();
        assert_eq!(
            profiles.rename(docs.id, "Docs").unwrap().name.as_str(),
            "Docs"
        );
    }

    #[test]
    fn a_rename_to_the_name_of_another_profile_is_refused() {
        let profiles = profiles();
        profiles.create("Docs").unwrap();
        let photos = profiles.create("Photos").unwrap();

        assert!(matches!(
            profiles.rename(photos.id, "DOCS"),
            Err(ProfileError::DuplicateName)
        ));
        assert_eq!(profiles.get(photos.id).unwrap().name.as_str(), "Photos");
    }

    #[test]
    fn a_rename_to_an_invalid_name_is_refused() {
        let profiles = profiles();
        let docs = profiles.create("Docs").unwrap();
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
    fn updates_the_folders_and_the_direction() {
        let profiles = profiles();
        let docs = profiles.create("Docs").unwrap();
        let sync = SyncPair {
            source: Some("/data/docs".into()),
            destination: Some("/backup/docs".into()),
            direction: crate::profile::SyncDirection::TwoWay,
        };

        let updated = profiles.update_sync(docs.id, sync.clone()).unwrap();

        assert_eq!(updated.sync, sync);
        assert_eq!(profiles.get(docs.id).unwrap().sync, sync);
        assert_eq!(profiles.list().unwrap().len(), 1);
    }

    #[test]
    fn a_pair_that_may_not_be_synced_is_not_saved() {
        let profiles = profiles();
        let docs = profiles.create("Docs").unwrap();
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
