//! Exercise clap through the real binary without touching the caller's database.
use crate::support::cli as cli_support;
use crate::support::project::Project;
use cli_support::invoke;
use std::{fs, process::Command};

use cucumber::{given, then, when};
use std::process::Output;

#[given("CLI has a project where brew calls roast")]
fn brew(world: &mut crate::World) {
    let project = Project::new("def roast():\n    return 'secret bean'\n\ndef brew():\n    return roast()\n");
    world.put(project);
}
fn export(project: &Project, args: &[&str]) -> String {
    let result = Command::new(env!("CARGO_BIN_EXE_matis"))
        .current_dir(&project.root)
        .env("DATABASE_PATH", &project.database)
        .args(["graph", "html"])
        .args(args)
        .output()
        .unwrap();
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    fs::read_to_string(project.root.join("matis.graph.html")).unwrap()
}
#[when("CLI exports a live offline graph")]
fn live(world: &mut crate::World) {
    world.put(export(world.get(), &[]));
}
#[when("CLI deletes brew.py and exports the saved graph")]
fn saved(world: &mut crate::World) {
    let project = world.get::<Project>();
    fs::remove_file(project.root.join("brew.py")).unwrap();
    world.put(Saved(export(project, &["--saved"])));
}
struct Saved(String);
#[then("CLI exports identical graphs with calls and metrics but no source text")]
fn compare(world: &mut crate::World) {
    let original = world.get::<String>();
    assert_eq!(&world.get::<Saved>().0, original);
    assert!(!original.contains("secret bean"));
    let data = original.split_once(r#"<script type="application/json" id="graph-data">"#).unwrap().1;
    let data: serde_json::Value = serde_json::from_str(data.split_once("</script>").unwrap().0).unwrap();
    let nodes = data["nodes"].as_array().unwrap();
    let id = |name: &str| nodes.iter().position(|node| node["name"] == name).unwrap();
    assert_eq!(nodes[id("brew")]["parent"], id("brew.py"));
    assert_eq!(nodes[id("brew")]["metrics"]["fanOut"], 1);
    assert_eq!(data["edges"], serde_json::json!([[id("brew"), id("roast"), "CALLS", 1]]));
}

#[given("CLI has a test file and a path containing a closing script tag")]
fn unsafe_path(world: &mut crate::World) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("test_hidden.py"), "def hidden(): pass").unwrap();
    fs::create_dir(root.join("<")).unwrap();
    fs::create_dir(root.join("</script>")).unwrap();
    fs::write(root.join("</script>/safe.py"), "def safe(): pass").unwrap();
    world.put(dir);
}
#[when("CLI exports the project to a custom HTML path")]
fn custom(world: &mut crate::World) {
    let root = world.get::<tempfile::TempDir>().path();
    let output = root.join("export.html");
    let result = invoke(&["graph", "html", "-f", root.to_str().unwrap(), "-o", output.to_str().unwrap()]);
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    let html = fs::read_to_string(output).unwrap();
    world.put(html);
}
#[then("CLI escapes the path and omits the test file")]
fn escapes(world: &mut crate::World) {
    let html = world.get::<String>();
    assert!(!html.contains("</script>/safe.py"));
    assert!(html.contains(r"\u003c/script>/safe.py"));
    assert!(!html.contains("test_hidden.py"));
}

fn stdout(world: &crate::World) -> &[u8] {
    let output = world.get::<Output>();
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty());
    &output.stdout
}
#[then(regex = r"^CLI prints help containing (.+) on standard output$")]
fn help(world: &mut crate::World, usage: String) {
    let help = std::str::from_utf8(stdout(world)).unwrap();
    assert!(help.contains(&usage) && help.contains("--help"), "{help}");
}
#[then("CLI prints a JSON list of available mutation rules")]
fn rules(world: &mut crate::World) {
    let payload: serde_json::Value = serde_json::from_slice(stdout(world)).unwrap();
    assert!(payload["rules"].is_array());
}
