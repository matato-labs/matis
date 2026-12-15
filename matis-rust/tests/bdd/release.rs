use crate::World;
use cucumber::{given, then, when};
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};
use tempfile::TempDir;

struct Build {
    root: TempDir,
    manifest: String,
}

impl Build {
    fn git(&self, args: &[&str]) -> String {
        let output = Command::new("git")
            .current_dir(self.root.path())
            .args([
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.com",
                "-c",
                "commit.gpgSign=false",
                "-c",
                "tag.gpgSign=false",
            ])
            .args(args)
            .output()
            .unwrap();
        stdout(&output)
    }

    fn file(&self, name: &str) -> PathBuf {
        self.root.path().join("matis-rust").join(name)
    }
}

fn stdout(output: &Output) -> String {
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

fn release(world: &mut World, args: &[&str]) {
    let output = Command::new("python3")
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/../scripts/releaseVersion.py"))
        .current_dir(world.get::<Build>().root.path())
        .args(args)
        .output()
        .unwrap();
    world.put(output);
}

#[given(regex = r"^the manifest declares version (\S+)$")]
fn manifest(world: &mut World, version: String) {
    let build = Build {
        root: tempfile::tempdir().unwrap(),
        manifest: format!(
            "[package]\nname = \"matis-rust\"\nversion = \"{version}\"\n\n[dependencies]\nother = {{ version = \"0.1.0\" }}\n"
        ),
    };
    build.git(&["init", "--quiet"]);
    build.git(&["commit", "--allow-empty", "-m", "previous release"]);
    fs::create_dir(build.root.path().join("matis-rust")).unwrap();
    fs::write(build.file("Cargo.toml"), &build.manifest).unwrap();
    world.put(build);
}

#[given(regex = r"^the previous release tags are (.+)$")]
fn previous(world: &mut World, tags: String) {
    let build = world.get::<Build>();
    for tag in tags.split_whitespace().filter(|tag| *tag != "none") {
        build.git(&["tag", tag]);
    }
}

#[given(regex = r"^the build commit has tag (\S+)$")]
fn current(world: &mut World, tag: String) {
    let build = world.get::<Build>();
    build.git(&["commit", "--allow-empty", "-m", "build"]);
    if tag != "none" {
        build.git(&["tag", &tag]);
    }
}

#[when("the release job selects a version")]
fn select(world: &mut World) {
    release(world, &[]);
}

#[then(regex = r"^the release version is (\S+)$")]
#[then(regex = r"^the newer stable tag is (\S+)$")]
fn version(world: &mut World, expected: String) {
    assert_eq!(stdout(world.get()), expected);
}

#[then("the release job rejects the version format")]
fn invalid(world: &mut World) {
    let output = world.get::<Output>();
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("ValueError: Expected a stable major.minor.patch version")
    );
}

#[given("a later commit has a release candidate")]
fn candidate(world: &mut World) {
    let build = world.get::<Build>();
    build.git(&["commit", "--allow-empty", "-m", "later build"]);
    build.git(&["tag", "v0.1.2-rc.1"]);
    build.git(&["checkout", "--detach", "HEAD~1"]);
}

#[when("the release job checks for a newer stable tag")]
fn newer(world: &mut World) {
    release(world, &["newer-tag"]);
}

#[then("there is no newer stable tag")]
fn no_newer(world: &mut World) {
    assert_eq!(stdout(world.get()), "");
}

#[when("the later commit is released as v0.1.2")]
fn stable(world: &mut World) {
    world.get::<Build>().git(&["tag", "-am", "stable", "v0.1.2", "v0.1.2-rc.1"]);
}

#[when("the release job switches to the later commit")]
fn switch(world: &mut World) {
    world.get::<Build>().git(&["checkout", "--detach", "v0.1.2"]);
}

const LOCK: &str = "version = 4\n\n[[package]]\nname = \"matis-rust\"\nversion = \"0.1.0\"\n\n[[package]]\nname = \"other\"\nversion = \"0.1.0\"\n";

#[given("the lockfile includes Matis and another package at 0.1.0")]
fn locked(world: &mut World) {
    fs::write(world.get::<Build>().file("Cargo.lock"), LOCK).unwrap();
}

#[given("the lockfile has no packages")]
fn empty(world: &mut World) {
    fs::write(world.get::<Build>().file("Cargo.lock"), "version = 4\n").unwrap();
}

#[when(regex = r"^the release job stamps version (\S+)$")]
fn stamp(world: &mut World, version: String) {
    release(world, &["stamp", &version]);
}

#[then("both files use 0.1.1 for Matis and 0.1.0 for the dependency")]
fn stamped(world: &mut World) {
    stdout(world.get());
    let build = world.get::<Build>();
    for (name, original) in [("Cargo.toml", build.manifest.as_str()), ("Cargo.lock", LOCK)] {
        assert_eq!(fs::read_to_string(build.file(name)).unwrap(), original.replacen("0.1.0", "0.1.1", 1));
    }
}

#[then("the release job reports a missing lockfile package and leaves the manifest unchanged")]
fn unchanged(world: &mut World) {
    let output = world.get::<Output>();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("exactly one matching Matis package"));
    let build = world.get::<Build>();
    assert_eq!(fs::read_to_string(build.file("Cargo.toml")).unwrap(), build.manifest);
}
