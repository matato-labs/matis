//! Traversal budgets count unseen edges, not previously visited adjacency rows.
use crate::support::project::Project;
use cucumber::{given, then, when};
use matis::{
    bootstrap::navigation_service,
    domain::navigation::{PathRequest, TraversalRequest},
};
use serde_json::{Value, json};

#[given("the navigation graph has three calls from a to b, one from a to c and one from b to d")]
fn repeated_calls(world: &mut crate::World) {
    world.put(Project::new(
        "def a():\n    b()\n    b()\n    b()\n    c()\n\ndef b():\n    d()\n\ndef c():\n    pass\n\ndef d():\n    pass\n",
    ));
}

#[when(expr = "navigation searches both ways from a to d with {int} nodes and {int} edges")]
fn search(world: &mut crate::World, max_nodes: usize, max_edges: usize) {
    let project = world.get::<Project>();
    let mut service = navigation_service(Some(&project.saved.repository_id), None, Some(&project.database)).unwrap();
    let traversal = TraversalRequest {
        key: project.key("a").into(),
        direction: "both".into(),
        relations: vec!["CALLS".into()],
        depth: 8,
        max_nodes,
        max_edges,
    };
    let result = service.path(&PathRequest { target: project.key("d").into(), traversal }).unwrap();
    world.put(result);
}

#[then("navigation finds a through b to d without truncation")]
fn found(world: &mut crate::World) {
    let project = world.get::<Project>();
    let result = world.get::<Value>();
    assert_eq!(result["status"], "found");
    assert_eq!(result["path"], json!(["a", "b", "d"].map(|name| project.key(name))));
    assert_eq!(result["truncated"], false);
    assert_eq!(result["boundaries"], json!([]));
}

#[then(expr = "navigation cannot determine the path because of {word}")]
fn truncated(world: &mut crate::World, reason: String) {
    let result = world.get::<Value>();
    assert_eq!(result["status"], "unknown");
    assert_eq!(result["truncated"], true);
    assert!(result["boundaries"].as_array().unwrap().iter().any(|b| b["reason"] == reason));
}

#[then(expr = "navigation returns exactly {int} {word}")]
fn count_step(world: &mut crate::World, count: usize, collection: String) {
    assert_eq!(world.get::<Value>()[collection].as_array().unwrap().len(), count);
}
