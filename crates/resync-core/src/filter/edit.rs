//! Changing one rule of a filter, of any kind: the rules as they are after it.

use std::path::Path;

use serde::{Deserialize, Serialize};

use super::{FilterError, FilterRules, PathKind};
use super::{add_global, add_mask, add_to_pair, global_inside, remove, remove_mask};

/// The kind of a rule - the list of the filter it is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RuleKind {
    Folder,
    File,
    Mask,
}

/// The global filter with `value` - an absolute path, or a mask - added as a rule of `kind`.
pub fn add_global_rule(
    rules: &FilterRules,
    kind: RuleKind,
    value: &str,
) -> Result<FilterRules, FilterError> {
    let mut next = rules.clone();
    match kind {
        RuleKind::Folder => {
            next.folders = add_global(&rules.folders, PathKind::Folder, value.as_ref())?
        }
        RuleKind::File => next.files = add_global(&rules.files, PathKind::File, value.as_ref())?,
        RuleKind::Mask => next.masks = add_mask(&rules.masks, value)?,
    }
    Ok(next)
}

/// The filter of a pair with `value` - an absolute path inside `source`, or a mask - added as a rule of
/// `kind`; a path is kept from the source.
pub fn add_pair_rule(
    rules: &FilterRules,
    kind: RuleKind,
    source: Option<&Path>,
    value: &str,
) -> Result<FilterRules, FilterError> {
    let mut next = rules.clone();
    let path = Path::new(value);
    match kind {
        RuleKind::Folder => {
            next.folders = add_to_pair(&rules.folders, PathKind::Folder, source, path)?;
        }
        RuleKind::File => next.files = add_to_pair(&rules.files, PathKind::File, source, path)?,
        RuleKind::Mask => next.masks = add_mask(&rules.masks, value)?,
    }
    Ok(next)
}

/// The filter without the rule `value` of `kind` - as the filter has it, or spelled another way.
pub fn remove_rule(rules: &FilterRules, kind: RuleKind, value: &str) -> FilterRules {
    let mut next = rules.clone();
    match kind {
        RuleKind::Folder => next.folders = remove(&rules.folders, value.as_ref()),
        RuleKind::File => next.files = remove(&rules.files, value.as_ref()),
        RuleKind::Mask => next.masks = remove_mask(&rules.masks, value),
    }
    next
}

/// What of the global filter acts in a pair of `roots`: its folders and files inside them, every mask.
pub fn global_in_pair<'a>(
    global: &FilterRules,
    roots: impl IntoIterator<Item = &'a Path> + Clone,
) -> FilterRules {
    let inside = |list| {
        roots
            .clone()
            .into_iter()
            .flat_map(|root| global_inside(list, root))
            .collect()
    };
    FilterRules {
        folders: inside(&global.folders),
        files: inside(&global.files),
        masks: global.masks.clone(),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn a_rule_of_each_kind_goes_to_its_list() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir(root.join("cache")).unwrap();
        fs::write(root.join("notes.txt"), "n").unwrap();
        let folder = root.join("cache");
        let file = root.join("notes.txt");

        let rules = FilterRules::default();
        let rules = add_global_rule(&rules, RuleKind::Folder, folder.to_str().unwrap()).unwrap();
        let rules = add_global_rule(&rules, RuleKind::File, file.to_str().unwrap()).unwrap();
        let rules = add_global_rule(&rules, RuleKind::Mask, "*.tmp").unwrap();
        assert_eq!(
            rules,
            FilterRules {
                folders: vec![folder.clone()],
                files: vec![file.clone()],
                masks: vec!["*.tmp".into()],
            }
        );

        let own = add_pair_rule(
            &FilterRules::default(),
            RuleKind::File,
            Some(root),
            file.to_str().unwrap(),
        )
        .unwrap();
        assert_eq!(own.files, vec![PathBuf::from("notes.txt")]);

        let rules = remove_rule(&rules, RuleKind::File, file.to_str().unwrap());
        let rules = remove_rule(&rules, RuleKind::Mask, "*.TMP");
        assert_eq!(
            rules,
            FilterRules {
                folders: vec![folder],
                ..FilterRules::default()
            }
        );
    }

    #[test]
    fn a_rule_refused_leaves_the_filter_as_it_is() {
        let rules = FilterRules::default();
        assert!(matches!(
            add_global_rule(&rules, RuleKind::Mask, "a/b"),
            Err(FilterError::InvalidMask)
        ));
        assert!(matches!(
            add_global_rule(&rules, RuleKind::File, "/no/such/file.txt"),
            Err(FilterError::Missing)
        ));
    }

    #[test]
    fn a_pair_has_the_global_paths_inside_its_roots_and_every_mask() {
        let global = FilterRules {
            folders: vec![PathBuf::from("/data/docs/cache"), PathBuf::from("/other")],
            files: vec![
                PathBuf::from("/backup/docs/secret.txt"),
                PathBuf::from("/other.txt"),
            ],
            masks: vec!["*.tmp".into()],
        };
        let roots = [Path::new("/data/docs"), Path::new("/backup/docs")];
        assert_eq!(
            global_in_pair(&global, roots),
            FilterRules {
                folders: vec![PathBuf::from("/data/docs/cache")],
                files: vec![PathBuf::from("/backup/docs/secret.txt")],
                masks: vec!["*.tmp".into()],
            }
        );
    }
}
