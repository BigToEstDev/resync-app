//! A pair whose folder the global filter holds may not be synced: nothing of that side would be.

use std::path::PathBuf;

use crate::fs_name::{Relation, path_key, relation};
use crate::profile::SyncPair;

/// Which folder of a pair is in the global filter - is a folder of it or inside one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairFiltered {
    Source,
    Destination,
}

/// Checks the chosen folders of `pair` against the global filter.
pub fn check_pair(pair: &SyncPair, global: &[PathBuf]) -> Result<(), PairFiltered> {
    let filtered = |folder: &Option<PathBuf>| {
        folder.as_deref().is_some_and(|folder| {
            let key = path_key(folder);
            global.iter().any(|g| {
                matches!(
                    relation(&key, &path_key(g)),
                    Relation::Same | Relation::Inside
                )
            })
        })
    };
    if filtered(&pair.source) {
        return Err(PairFiltered::Source);
    }
    if filtered(&pair.destination) {
        return Err(PairFiltered::Destination);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(source: &str, destination: &str) -> SyncPair {
        SyncPair {
            source: Some(source.into()),
            destination: Some(destination.into()),
            ..SyncPair::default()
        }
    }

    #[test]
    fn a_folder_in_the_global_filter_or_inside_one_is_found() {
        let global = vec![PathBuf::from("/data/cache"), PathBuf::from("/backup")];
        assert_eq!(
            check_pair(&pair("/data/cache", "/other"), &global),
            Err(PairFiltered::Source)
        );
        assert_eq!(
            check_pair(&pair("/data/cache/a", "/other"), &global),
            Err(PairFiltered::Source)
        );
        assert_eq!(
            check_pair(&pair("/data/docs", "/backup/docs"), &global),
            Err(PairFiltered::Destination)
        );
    }

    #[test]
    fn a_folder_holding_a_filtered_one_or_not_chosen_is_fine() {
        let global = vec![PathBuf::from("/data/cache")];
        assert_eq!(check_pair(&pair("/data", "/other"), &global), Ok(()));
        assert_eq!(check_pair(&SyncPair::default(), &global), Ok(()));
    }
}
