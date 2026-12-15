use crate::support::assert_json;
use serde_json::{Map, Value, json};
use std::path::Path;

fn root_string(value: &str, root: &str, replacement: &str) -> String {
    if value == root || value.starts_with(&format!("{root}/")) {
        format!("{replacement}{}", &value[root.len()..])
    } else {
        value.to_owned()
    }
}

fn normalize_root(value: &Value, root: &str, replacement: &str) -> Value {
    match value {
        Value::Object(fields) => fields
            .iter()
            .map(|(key, value)| (key.clone(), normalize_root(value, root, replacement)))
            .collect::<Map<_, _>>()
            .into(),
        Value::Array(items) => items.iter().map(|item| normalize_root(item, root, replacement)).collect(),
        Value::String(value) => json!(root_string(value, root, replacement)),
        _ => value.clone(),
    }
}

pub(super) fn normalize_response(response: &Value, root: &Path, metadata: &Value) -> Value {
    let mut response = response.clone();
    for (key, placeholder) in
        [("repositoryId", "<repository-id>"), ("graphRevision", "<graph-revision>"), ("indexedAt", "<indexed-at>")]
    {
        assert!(metadata[key].as_str().is_some_and(|value| !value.is_empty()), "nonempty metadata {key}");
        assert_json(&response[key], &metadata[key], &format!("/{key}"));
        response[key] = json!(placeholder);
    }
    let replacement = format!("/samples/coffee/{}", root.file_name().unwrap().to_str().unwrap());
    normalize_root(&response, root.to_str().unwrap(), &replacement)
}
