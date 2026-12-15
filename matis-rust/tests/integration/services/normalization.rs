#[path = "normalize.rs"]
mod normalize;
use crate::support::assert_json;
use cucumber::{given, then, when};
use normalize::normalize_response;
use serde_json::{Value, json};
use std::path::Path;

struct Response {
    metadata: Value,
    graph: Value,
}

#[given("a navigation response with ordered nodes, call evidence and source lines")]
fn response(world: &mut crate::World) {
    let metadata = json!({"repositoryId":"repo", "graphRevision":"revision", "indexedAt":"timestamp"});
    let graph = json!({"repositoryId":"repo", "graphRevision":"revision", "indexedAt":"timestamp",
        "root":"/checkout/python", "absolutePath":"/checkout/python/report.py", "nodes":[{"stableKey":"z"},{"stableKey":"a"}],
        "edges":[{"evidence":"render()", "confidence":"INFERRED", "ordinal":7}], "source":{"lines":["def render():","    return 1"]}});
    world.put(Response { metadata, graph });
}

#[given(expr = "the navigation response disagrees with the stored {word}")]
fn mismatch(world: &mut crate::World, field: String) {
    world.get_mut::<Response>().graph[field] = json!("different");
}

#[when("navigation normalizes the response for comparison")]
fn normalize(world: &mut crate::World) {
    let Response { metadata, graph } = world.get::<Response>();
    let result = std::panic::catch_unwind(|| normalize_response(graph, Path::new("/checkout/python"), metadata));
    world.put(result.ok());
}

#[then("navigation replaces only checkout paths and revision metadata without changing the original")]
fn preserves_content(world: &mut crate::World) {
    let response = &world.get::<Response>().graph;
    let mut expected = response.clone();
    expected["repositoryId"] = json!("<repository-id>");
    expected["graphRevision"] = json!("<graph-revision>");
    expected["indexedAt"] = json!("<indexed-at>");
    expected["root"] = json!("/samples/coffee/python");
    expected["absolutePath"] = json!("/samples/coffee/python/report.py");
    assert_json(world.get::<Option<Value>>().as_ref().unwrap(), &expected, "");
    assert_eq!(response["graphRevision"], "revision");
}

#[then("navigation rejects the inconsistent response")]
fn rejects(world: &mut crate::World) {
    assert!(world.get::<Option<Value>>().is_none());
}
