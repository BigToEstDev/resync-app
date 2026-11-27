//! The filter as a file of an older version keeps it - a list of folders - brought to [`FilterRules`].
//!
//! [`FilterRules`]: super::FilterRules

use serde_json::{Map, Value};

/// Makes the `filter` of `owner` - an object of the settings or of a pair - the rules: a list of folders
/// becomes their `folders`; no filter or one already of the rules stays. Whether it changed.
pub(crate) fn folders_to_rules(owner: &mut Map<String, Value>) -> bool {
    let Some(filter) = owner.get_mut("filter") else {
        return false;
    };
    if !filter.is_array() {
        return false;
    }
    let folders = filter.take();
    *filter = Value::Object(Map::from_iter([("folders".to_string(), folders)]));
    true
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn object(value: Value) -> Map<String, Value> {
        let Value::Object(map) = value else {
            unreachable!()
        };
        map
    }

    #[test]
    fn a_list_of_folders_becomes_the_folders_of_the_rules() {
        let mut owner = object(json!({ "theme": "dark", "filter": ["/data/cache"] }));
        assert!(folders_to_rules(&mut owner));
        assert_eq!(
            Value::Object(owner),
            json!({ "theme": "dark", "filter": { "folders": ["/data/cache"] } })
        );
    }

    #[test]
    fn no_filter_or_the_rules_stay() {
        let mut none = object(json!({ "theme": "dark" }));
        assert!(!folders_to_rules(&mut none));
        assert_eq!(Value::Object(none), json!({ "theme": "dark" }));

        let rules = json!({ "filter": { "masks": ["*.tmp"] } });
        let mut owner = object(rules.clone());
        assert!(!folders_to_rules(&mut owner));
        assert_eq!(Value::Object(owner), rules);
    }
}
