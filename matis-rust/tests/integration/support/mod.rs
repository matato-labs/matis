//! Snapshot loading and normalization.
mod common;
pub use common::{assert_json, fixtures};
use serde_json::{Value, json};
use std::{fs, path::Path};

pub fn snapshot(relative: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/snapshots").join(relative);
    serde_json::from_slice(&fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))).unwrap()
}

pub fn assert_artifact(language: &str, graph: &Value) {
    let root = fixtures().join(language);
    assert_eq!(graph["repository"]["path"], root.to_str().unwrap());
    let indexed_at = graph["repository"]["indexedAt"].as_str().expect("indexedAt string");
    chrono::DateTime::parse_from_rfc3339(indexed_at).expect("timezone-aware indexedAt");
    assert_eq!(graph["nodes"][0]["properties"]["absolutePath"], root.to_str().unwrap());
    let mut actual = graph.clone();
    actual["repository"].as_object_mut().unwrap().remove("indexedAt");
    let canonical = format!("/samples/coffee/{language}");
    actual["repository"]["path"] = json!(canonical);
    actual["nodes"][0]["properties"]["absolutePath"] = json!(canonical);
    assert_json(&actual, &snapshot(&format!("coffee/{language}/graph.json")), "");
}
