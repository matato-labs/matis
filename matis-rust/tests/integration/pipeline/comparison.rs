use crate::support::assert_json;
use cucumber::{given, then, when};
use serde_json::{Value, json};
use std::{fs, path::Path};

#[when(expr = "the pipeline locates the {word} directory")]
fn locate(world: &mut crate::World, name: String) {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    world.put(fs::symlink_metadata(tests.join(name)).unwrap().file_type());
}

#[then("the pipeline directory is local and not a symbolic link")]
fn local(world: &mut crate::World) {
    assert!(world.get::<fs::FileType>().is_dir());
}

#[given("a pipeline graph with ordered nodes and inferred confidence")]
fn graph(world: &mut crate::World) {
    world.put(json!({"nodes": [{"stableKey":"z"}, {"stableKey":"a"}], "confidence":"INFERRED"}));
}

#[when("the pipeline compares an identical graph")]
fn identical(world: &mut crate::World) {
    let graph = world.get::<Value>().clone();
    compare(world, graph);
}

#[when("the pipeline compares a graph with reversed nodes")]
fn reversed(world: &mut crate::World) {
    let mut changed = world.get::<Value>().clone();
    changed["nodes"].as_array_mut().unwrap().reverse();
    compare(world, changed);
}

#[when("the pipeline compares a graph without confidence")]
fn missing(world: &mut crate::World) {
    let mut changed = world.get::<Value>().clone();
    changed.as_object_mut().unwrap().remove("confidence");
    compare(world, changed);
}

fn compare(world: &mut crate::World, graph: Value) {
    let original = world.get::<Value>();
    let equal = std::panic::catch_unwind(|| assert_json(&graph, original, "")).is_ok();
    world.put(equal);
}

#[then("the pipeline graphs match")]
fn matches(world: &mut crate::World) {
    assert!(*world.get::<bool>());
}

#[then("the pipeline graphs differ")]
fn differs(world: &mut crate::World) {
    assert!(!*world.get::<bool>());
}
