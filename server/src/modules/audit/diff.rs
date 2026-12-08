use serde_json::{Map, Value, json};

use super::types::Snapshot;

pub fn diff(before: Option<&Snapshot>, after: Option<&Snapshot>) -> Value {
    let empty = Snapshot::new();
    let (before, after) = (before.unwrap_or(&empty), after.unwrap_or(&empty));
    let mut keys: Vec<&String> = before.keys().chain(after.keys()).collect();
    keys.sort();
    keys.dedup();

    let changes: Map<String, Value> = keys
        .into_iter()
        .filter_map(|key| {
            let from = before.get(key).cloned().unwrap_or(Value::Null);
            let to = after.get(key).cloned().unwrap_or(Value::Null);
            (from != to).then(|| (key.clone(), json!({ "from": from, "to": to })))
        })
        .collect();
    Value::Object(changes)
}

pub fn has_changes(changes: &Value) -> bool {
    changes.as_object().is_some_and(|fields| !fields.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(value: Value) -> Snapshot {
        value.as_object().cloned().unwrap_or_default()
    }

    #[test]
    fn only_changed_fields_are_kept() {
        let before = snapshot(json!({ "name": "Иван", "position": "Dev" }));
        let after = snapshot(json!({ "name": "Иван", "position": "Lead" }));
        assert_eq!(diff(Some(&before), Some(&after)), json!({ "position": { "from": "Dev", "to": "Lead" } }));
    }

    #[test]
    fn creation_and_deletion_compare_with_null() {
        let state = snapshot(json!({ "name": "Иван" }));
        assert_eq!(diff(None, Some(&state)), json!({ "name": { "from": null, "to": "Иван" } }));
        assert_eq!(diff(Some(&state), None), json!({ "name": { "from": "Иван", "to": null } }));
    }

    #[test]
    fn identical_snapshots_have_no_changes() {
        let state = snapshot(json!({ "name": "Иван" }));
        assert!(!has_changes(&diff(Some(&state), Some(&state))));
    }
}
