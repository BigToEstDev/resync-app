use serde::{Deserialize, Serialize};

use super::ProfileError;

/// The longest name of a profile, in characters (not bytes).
pub const MAX_NAME_CHARS: usize = 64;

/// The name of a profile as the user sees it: trimmed, not empty, at most `MAX_NAME_CHARS` characters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ProfileName(String);

impl ProfileName {
    pub fn parse(raw: &str) -> Result<Self, ProfileError> {
        let name = raw.trim();
        if name.is_empty() {
            return Err(ProfileError::EmptyName);
        }
        if name.chars().count() > MAX_NAME_CHARS {
            return Err(ProfileError::NameTooLong {
                max: MAX_NAME_CHARS,
            });
        }
        Ok(Self(name.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Two names are the same profile name regardless of the case: "Docs" and "docs".
    pub fn same_as(&self, other: &ProfileName) -> bool {
        self.0.to_lowercase() == other.0.to_lowercase()
    }
}

impl TryFrom<String> for ProfileName {
    type Error = ProfileError;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        Self::parse(&raw)
    }
}

impl From<ProfileName> for String {
    fn from(name: ProfileName) -> Self {
        name.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_the_name() {
        assert_eq!(ProfileName::parse("  Docs ").unwrap().as_str(), "Docs");
    }

    #[test]
    fn an_empty_name_is_refused() {
        assert!(matches!(
            ProfileName::parse("   "),
            Err(ProfileError::EmptyName)
        ));
    }

    #[test]
    fn the_length_is_in_characters() {
        let longest = "я".repeat(MAX_NAME_CHARS);
        assert!(ProfileName::parse(&longest).is_ok());

        let too_long = "я".repeat(MAX_NAME_CHARS + 1);
        assert!(matches!(
            ProfileName::parse(&too_long),
            Err(ProfileError::NameTooLong {
                max: MAX_NAME_CHARS
            })
        ));
    }

    #[test]
    fn names_differing_in_case_are_the_same() {
        let a = ProfileName::parse("Фото").unwrap();
        let b = ProfileName::parse("фОТО").unwrap();
        assert!(a.same_as(&b));
    }
}
