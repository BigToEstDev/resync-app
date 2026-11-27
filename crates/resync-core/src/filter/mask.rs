//! A mask of the names of files: `*` - any characters, none too; `?` - one character; anything else - that
//! character. Matched with the whole name, the case ignored on every system: `*.TMP` holds `a.tmp`.

use super::FilterError;

/// The characters that part the folders of a path: a mask is matched with a name, never a path.
const SEPARATORS: [char; 2] = ['/', '\\'];

/// A mask ready to be matched - its characters in the lower case.
#[derive(Debug, Clone)]
pub struct Mask {
    pattern: Vec<char>,
}

impl Mask {
    /// `raw` is a mask of the filter - checked when it was added ([`add_mask`]).
    pub fn new(raw: &str) -> Self {
        Self {
            pattern: lower(raw),
        }
    }

    /// Whether `name` - the name of a file - is held by the mask.
    ///
    /// Greedy, going back to the last `*` only: at most the length of the name times that of the mask,
    /// whatever the mask - no pattern makes it slow.
    pub fn matches(&self, name: &str) -> bool {
        let name = lower(name);
        let pattern = &self.pattern;
        let (mut n, mut p) = (0, 0);
        // The last `*` met, and where in the name it took its characters up to
        let mut star: Option<(usize, usize)> = None;

        while n < name.len() {
            match pattern.get(p) {
                Some('*') => {
                    star = Some((p, n));
                    p += 1;
                }
                Some(&c) if c == '?' || c == name[n] => {
                    p += 1;
                    n += 1;
                }
                _ => match star {
                    // The `*` takes one character more
                    Some((star_p, star_n)) => {
                        p = star_p + 1;
                        n = star_n + 1;
                        star = Some((star_p, star_n + 1));
                    }
                    None => return false,
                },
            }
        }
        pattern[p..].iter().all(|&c| c == '*')
    }
}

/// The masks of a filter with `raw` added - its spaces around taken off: not empty, a name and not a
/// path, not in the list yet in whatever case.
pub fn add_mask(list: &[String], raw: &str) -> Result<Vec<String>, FilterError> {
    let mask = check_mask(raw)?;
    let key = lower(mask);
    if list.iter().any(|added| lower(added) == key) {
        return Err(FilterError::Duplicate);
    }
    let mut next = list.to_vec();
    next.push(mask.to_string());
    Ok(next)
}

/// The masks of a filter without `mask` - in whatever case it is spelled.
pub fn remove_mask(list: &[String], mask: &str) -> Vec<String> {
    let key = lower(mask.trim());
    list.iter()
        .filter(|added| lower(added) != key)
        .cloned()
        .collect()
}

/// `raw` without the spaces around, when it may be a mask of a filter.
pub fn check_mask(raw: &str) -> Result<&str, FilterError> {
    let mask = raw.trim();
    if mask.is_empty() {
        return Err(FilterError::EmptyMask);
    }
    if mask.contains(SEPARATORS) {
        return Err(FilterError::InvalidMask);
    }
    Ok(mask)
}

fn lower(text: &str) -> Vec<char> {
    text.chars().flat_map(char::to_lowercase).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matches(mask: &str, name: &str) -> bool {
        Mask::new(mask).matches(name)
    }

    #[test]
    fn a_star_is_any_characters_none_too() {
        assert!(matches("*.tmp", "a.tmp"));
        assert!(matches("*.tmp", ".tmp"));
        assert!(matches("~$*", "~$report.docx"));
        assert!(matches("*", "anything"));
        assert!(matches("*", ""));
        assert!(matches("a*b*c", "a-b-b-c"));
        assert!(matches("**.log", "x.log"));
        assert!(!matches("*.tmp", "a.tmp.bak"));
        assert!(!matches("a*b*c", "a-b-b-d"));
    }

    #[test]
    fn a_question_mark_is_one_character() {
        assert!(matches("?.txt", "a.txt"));
        assert!(!matches("?.txt", ".txt"));
        assert!(!matches("?.txt", "ab.txt"));
        assert!(matches("??", "ыю"));
    }

    #[test]
    fn the_whole_name_is_matched_the_case_ignored() {
        assert!(matches("Thumbs.db", "thumbs.DB"));
        assert!(matches("*.TMP", "Отчёт.tmp"));
        assert!(matches("ОТЧЁТ.*", "отчёт.docx"));
        assert!(!matches("Thumbs.db", "Thumbs.db.old"));
        assert!(!matches("humbs.db", "Thumbs.db"));
        assert!(!matches("", "a"));
    }

    #[test]
    fn a_long_name_with_many_stars_is_matched_fast() {
        let mask = "*a".repeat(30) + "b";
        let name = "a".repeat(10_000);
        assert!(!matches(&mask, &name));
    }

    #[test]
    fn a_mask_is_added_trimmed_once_in_any_case() {
        let list = add_mask(&[], "  *.tmp ").unwrap();
        assert_eq!(list, vec!["*.tmp".to_string()]);
        assert!(matches!(
            add_mask(&list, "*.TMP"),
            Err(FilterError::Duplicate)
        ));
        assert_eq!(add_mask(&list, "Thumbs.db").unwrap().len(), 2);
    }

    #[test]
    fn an_empty_mask_or_a_path_is_refused() {
        assert!(matches!(add_mask(&[], " "), Err(FilterError::EmptyMask)));
        for mask in ["cache/*.tmp", r"cache\*.tmp", "/"] {
            assert!(
                matches!(add_mask(&[], mask), Err(FilterError::InvalidMask)),
                "{mask}"
            );
        }
    }

    #[test]
    fn a_mask_is_removed_in_any_case() {
        let list = vec!["*.tmp".to_string(), "Thumbs.db".to_string()];
        assert_eq!(remove_mask(&list, "THUMBS.DB"), vec!["*.tmp".to_string()]);
        assert_eq!(remove_mask(&list, "other"), list);
    }
}
