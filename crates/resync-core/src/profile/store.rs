use std::fmt::Display;

use serde::Serialize;
use serde::de::DeserializeOwned;
use time::OffsetDateTime;

use super::ProfileError;

/// What is kept one per file: a profile, a preset.
pub trait Record: Clone + Serialize + DeserializeOwned {
    type Id: Copy + Eq + Display;
    /// The version written into the file; a newer app migrates an older file by it.
    const FORMAT_VERSION: u32;

    fn id(&self) -> Self::Id;
    fn created_at(&self) -> OffsetDateTime;
}

/// Where the records are kept. Knows no rules - those are in `Profiles` and `Presets`.
pub trait Store<T: Record> {
    /// Every record that can be read, oldest first.
    fn load_all(&self) -> Result<Vec<T>, ProfileError>;
    /// `ProfileError::NotFound` when there is no such record.
    fn load(&self, id: T::Id) -> Result<T, ProfileError>;
    /// Creates the record or replaces the one with its id.
    fn save(&self, record: &T) -> Result<(), ProfileError>;
    /// `ProfileError::NotFound` when there is no such record.
    fn remove(&self, id: T::Id) -> Result<(), ProfileError>;
}

/// The records in memory: the rules are tested apart from the files.
#[cfg(test)]
pub(crate) struct MemoryStore<T>(std::cell::RefCell<Vec<T>>);

#[cfg(test)]
impl<T> Default for MemoryStore<T> {
    fn default() -> Self {
        Self(std::cell::RefCell::new(Vec::new()))
    }
}

#[cfg(test)]
impl<T: Record> Store<T> for MemoryStore<T> {
    fn load_all(&self) -> Result<Vec<T>, ProfileError> {
        Ok(self.0.borrow().clone())
    }

    fn load(&self, id: T::Id) -> Result<T, ProfileError> {
        self.0
            .borrow()
            .iter()
            .find(|r| r.id() == id)
            .cloned()
            .ok_or(ProfileError::NotFound)
    }

    fn save(&self, record: &T) -> Result<(), ProfileError> {
        let mut records = self.0.borrow_mut();
        match records.iter_mut().find(|r| r.id() == record.id()) {
            Some(existing) => *existing = record.clone(),
            None => records.push(record.clone()),
        }
        Ok(())
    }

    fn remove(&self, id: T::Id) -> Result<(), ProfileError> {
        let mut records = self.0.borrow_mut();
        let before = records.len();
        records.retain(|r| r.id() != id);
        if records.len() == before {
            return Err(ProfileError::NotFound);
        }
        Ok(())
    }
}
