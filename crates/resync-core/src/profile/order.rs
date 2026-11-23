use std::collections::HashMap;

use super::{Profile, ProfileId};

/// Puts `profiles` (oldest first) in the order of the tabs the user arranged.
///
/// A profile missing from `order` - created after the last arrangement, or before there was any - goes to
/// the end, keeping the order of creation. An id of a profile deleted since is skipped.
pub fn arrange(profiles: Vec<Profile>, order: &[ProfileId]) -> Vec<Profile> {
    let rank: HashMap<ProfileId, usize> = order
        .iter()
        .enumerate()
        .map(|(index, id)| (*id, index))
        .collect();

    let mut profiles = profiles;
    // Stable: the profiles without a rank keep the order of creation among themselves
    profiles.sort_by_key(|p| rank.get(&p.id).copied().unwrap_or(usize::MAX));
    profiles
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::{PresetId, ProfileName};

    fn profiles(names: &[&str]) -> Vec<Profile> {
        let preset = PresetId::new();
        names
            .iter()
            .map(|n| Profile::new(preset, ProfileName::parse(n).unwrap()))
            .collect()
    }

    fn names(profiles: &[Profile]) -> Vec<&str> {
        profiles.iter().map(|p| p.name.as_str()).collect()
    }

    #[test]
    fn follows_the_order() {
        let all = profiles(&["a", "b", "c"]);
        let order = [all[2].id, all[0].id, all[1].id];
        assert_eq!(names(&arrange(all, &order)), ["c", "a", "b"]);
    }

    #[test]
    fn profiles_outside_the_order_go_last_in_the_order_of_creation() {
        let all = profiles(&["a", "b", "c", "d"]);
        let order = [all[2].id];
        assert_eq!(names(&arrange(all, &order)), ["c", "a", "b", "d"]);
    }

    #[test]
    fn ids_of_deleted_profiles_are_skipped() {
        let all = profiles(&["a", "b"]);
        let order = [ProfileId::new(), all[1].id, all[0].id];
        assert_eq!(names(&arrange(all, &order)), ["b", "a"]);
    }

    #[test]
    fn no_order_is_the_order_of_creation() {
        let all = profiles(&["a", "b"]);
        assert_eq!(names(&arrange(all, &[])), ["a", "b"]);
    }
}
