use super::{Profile, ProfileError, ProfileId};

/// Where the profiles are kept. Knows no rules - those are in `Profiles`.
pub trait ProfileStore {
    /// Every profile that can be read, oldest first.
    fn load_all(&self) -> Result<Vec<Profile>, ProfileError>;
    /// `ProfileError::NotFound` when there is no such profile.
    fn load(&self, id: ProfileId) -> Result<Profile, ProfileError>;
    /// Creates the profile or replaces the one with its id.
    fn save(&self, profile: &Profile) -> Result<(), ProfileError>;
    /// `ProfileError::NotFound` when there is no such profile.
    fn remove(&self, id: ProfileId) -> Result<(), ProfileError>;
}
