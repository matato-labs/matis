//! Actual native CLI regressions. Expected forms and errors were paired with Click's CLI oracle.
use crate::support::project;
use project::Project;
use serde_json::{Value, json};
use std::process::{Command, Output};

impl Project {
    fn invoke(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_matis"))
            .current_dir(&self.root)
            .env("DATABASE_PATH", &self.database)
            .env("COLUMNS", "80")
            .args(["graph", "--project", &self.saved.repository_id])
            .args(args)
            .output()
            .unwrap()
    }
}
fn payload(output: Output) -> Value {
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(output.stderr.is_empty());
    serde_json::from_slice(&output.stdout).unwrap()
}

use cucumber::{given, then, when};
#[given("CLI has an indexed brew function")]
fn project(world: &mut crate::World) {
    world.put(Project::default());
}

fn decimal(text: &str) -> String {
    text.replace("[space]", " ")
        .replace("[500 digits]", &"1234567890".repeat(50))
        .replace("[100 nines]", &"9".repeat(100))
}
#[when(regex = r"^CLI finds brew with limit (.+)$")]
fn find(world: &mut crate::World, text: String) {
    world.put(payload(world.get::<Project>().invoke(&["find", "brew", "--limit", &decimal(&text)])));
}
#[then(regex = r"^CLI returns brew with limit (\d+)$")]
fn found(world: &mut crate::World, number: usize) {
    let result = world.get::<Value>();
    assert_eq!(result["filters"]["limit"], number);
    assert!(
        result["nodes"].as_array().unwrap().iter().any(|node| node["stableKey"] == world.get::<Project>().key("brew"))
    );
}
#[when(regex = r"^CLI requests brew context with depth (.+)$")]
fn context(world: &mut crate::World, text: String) {
    let fixture = world.get::<Project>();
    world.put(payload(fixture.invoke(&["context", fixture.key("brew"), "--depth", &text])));
}
#[then(regex = r"^CLI returns context with depth (\d+)$")]
fn depth(world: &mut crate::World, n: usize) {
    assert_eq!(world.get::<Value>()["filters"]["depth"], n);
}
#[when(regex = r"^CLI lists brew.py children at offset (.+)$")]
fn children(world: &mut crate::World, text: String) {
    world.put(world.get::<Project>().invoke(&["children", "file:brew.py", "--offset", &decimal(&text)]));
}
#[then("CLI lists brew first")]
fn first(world: &mut crate::World) {
    assert_eq!(payload(world.take())["nodes"][0]["stableKey"], world.get::<Project>().key("brew"));
}
#[then("CLI returns no more children")]
fn end(world: &mut crate::World) {
    assert_eq!(payload(world.take())["nodes"], json!([]));
}
#[then("CLI reports SQLite integer overflow instead of returning another page")]
fn overflow(world: &mut crate::World) {
    let result = world.get::<Output>();
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
    assert_eq!(
        serde_json::from_slice::<Value>(&result.stderr).unwrap(),
        json!({"error":"Python int too large to convert to SQLite INTEGER"})
    );
}

#[when("CLI requests duplicate context relations with control whitespace")]
fn relations(world: &mut crate::World) {
    let fixture = world.get::<Project>();
    let relations = "\u{1c}calls\u{1c}, \u{1c}, references, CALLS";
    world.put(payload(fixture.invoke(&["context", fixture.key("brew"), "--relations", relations])));
}
#[then("CLI returns only CALLS and REFERENCES filters")]
fn normalized(world: &mut crate::World) {
    assert_eq!(world.get::<Value>()["filters"]["relations"], json!(["CALLS", "REFERENCES"]));
}
#[when("CLI requests context relations containing only control whitespace")]
fn blank(world: &mut crate::World) {
    let fixture = world.get::<Project>();
    world.put(fixture.invoke(&["context", fixture.key("brew"), "--relations", "\u{1c}"]));
}
#[then("CLI asks for comma-separated relations")]
fn hint(world: &mut crate::World) {
    let empty = world.take::<Output>();
    assert_eq!(empty.status.code(), Some(2));
    assert!(String::from_utf8(empty.stderr).unwrap().contains("Choose comma-separated relations"));
}

#[when(regex = r"^CLI requests brew source in JSON and text from line (.+)$")]
fn source(world: &mut crate::World, input: String) {
    let fixture = world.get::<Project>();
    let decimal = decimal(&input);
    let result = payload(fixture.invoke(&["source", fixture.key("brew"), "--start-line", &decimal]));
    let text = fixture.invoke(&["source", fixture.key("brew"), "--start-line", &decimal, "--format", "text"]);
    world.put((decimal, result, text));
}
#[then("CLI preserves the exact line in both formats and reports an empty final page")]
fn exact(world: &mut crate::World) {
    let (decimal, result, text) = world.take::<(String, Value, Output)>();
    assert_eq!(result["filters"]["startLine"].to_string(), decimal);
    assert_eq!(result["source"]["startLine"].to_string(), decimal);
    assert_eq!(result["source"]["endLine"], 2);
    assert_eq!(result["source"]["lines"], json!([]));
    assert_eq!(result["source"]["nextStartLine"], Value::Null);
    assert_eq!(result["source"]["truncated"], false);
    assert!(text.status.success());
    assert!(text.stderr.is_empty());
    assert_eq!(String::from_utf8(text.stdout).unwrap().matches(&format!("\"startLine\": {decimal}")).count(), 2);
}
