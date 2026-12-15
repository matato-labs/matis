use crate::support::cli::invoke;
use cucumber::{given, then, when};
use std::{
    path::PathBuf,
    process::{Command, Output},
};

#[when(regex = r"^CLI executes (matis.*)$")]
fn execute(world: &mut crate::World, command: String) {
    let args = command.split_whitespace().skip(1).map(|arg| arg.replace("[newline]", "\n")).collect::<Vec<_>>();
    world.put(invoke(&args.iter().map(String::as_str).collect::<Vec<_>>()));
}
#[then(regex = r"^CLI exits with usage status and suggests help for (.+)$")]
fn usage(world: &mut crate::World, marker: String) {
    let output = world.get::<Output>();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(&marker) && stderr.contains("--help"), "{stderr}");
}
#[then("CLI exits with usage status and only standard error")]
fn rejected(world: &mut crate::World) {
    let output = world.get::<Output>();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(output.stdout.is_empty());
    assert!(!output.stderr.is_empty());
}

#[given("CLI graph database is under an absent directory")]
fn missing(world: &mut crate::World) {
    let root = tempfile::tempdir().unwrap();
    world.put(root.path().join("absent").join("graph.sqlite"));
    world.put(root);
}
#[when("CLI reads the graph overview")]
fn overview(world: &mut crate::World) {
    let database = world.get::<PathBuf>();
    let output = Command::new(env!("CARGO_BIN_EXE_matis"))
        .env("DATABASE_PATH", database)
        .args(["graph", "overview"])
        .output()
        .unwrap();
    world.put(output);
}
#[then("CLI reports a database connection failure without creating the directory")]
fn connection(world: &mut crate::World) {
    let database = world.get::<PathBuf>();
    let output = world.get::<Output>();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&output.stderr).unwrap(),
        serde_json::json!({"error": format!(
            "Cannot read graph database {}: (sqlite3.OperationalError) unable to open database file\n(Background on this error at: https://sqlalche.me/e/21/e3q8). Index the project after explicitly migrating the database.", database.display()
        )})
    );
    assert!(!database.parent().unwrap().exists());
}

#[given("CLI project path names a regular file")]
fn regular(world: &mut crate::World) {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("README.md");
    std::fs::write(&file, "not a directory").unwrap();
    world.put(root);
    world.put(file);
}
#[when("CLI checks that file as a project")]
fn check(world: &mut crate::World) {
    let file = world.get::<PathBuf>();
    let output = invoke(&["check", "-f", file.to_str().unwrap()]);
    world.put(output);
}
#[then("CLI identifies the unreadable configuration path")]
fn unreadable(world: &mut crate::World) {
    let output = world.take::<Output>();
    let file = world.get::<PathBuf>();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8(output.stderr).unwrap().contains(file.join("matis.json").to_str().unwrap()));
}
