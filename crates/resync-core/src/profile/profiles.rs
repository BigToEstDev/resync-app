use super::{Profile, ProfileError, ProfileId, ProfileName, ProfileStore};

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

        fn save(&self, profile: &Profile) -> Result<(), ProfileError> {
            self.0.borrow_mut().push(profile.clone());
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
}
