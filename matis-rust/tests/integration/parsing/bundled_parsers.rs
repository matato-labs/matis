use cucumber::{gherkin::Step, given, then, when};
use matis::parsing::discovery::SUPPORTED_LANGUAGES;
use serde_json::Value;
use std::{collections::BTreeSet, fs, process::Command};

#[given("the parser build guard is compiled")]
fn compile_guard(world: &mut crate::World) -> anyhow::Result<()> {
    let workspace = tempfile::tempdir()?;
    let guard = workspace.path().join(format!("parser-build-guard{}", std::env::consts::EXE_SUFFIX));
    let compiled = Command::new("rustc")
        .args(["--edition=2024", "--crate-name", "parser_build_guard"])
        .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("build.rs"))
        .arg("-o")
        .arg(&guard)
        .output()?;
    assert!(compiled.status.success(), "{compiled:?}");
    world.put((workspace, guard));
    Ok(())
}

#[when("the parser build guard checks these configurations")]
fn check_guard(world: &mut crate::World, step: &Step) -> anyhow::Result<()> {
    let (workspace, guard) = world.get::<(tempfile::TempDir, std::path::PathBuf)>();
    let languages =
        SUPPORTED_LANGUAGES.iter().copied().filter(|language| *language != "jsx").collect::<Vec<_>>().join(",");
    let mut results = vec![];
    for row in step.table.as_ref().unwrap().rows.iter().skip(1) {
        let selected = match row[0].as_str() {
            "catalog" => languages.as_str(),
            "padded ALL" => " ALL ",
            other => other,
        };
        let mode = &row[1];
        let output = Command::new(guard)
            .current_dir(workspace.path())
            .env_clear()
            .env("TSLP_LANGUAGES", selected)
            .env("TSLP_LINK_MODE", mode)
            .output()?;
        results.push((output, row[2] == "accept"));
    }
    world.put(results);
    Ok(())
}

#[then("the parser build guard accepts only complete static bundles and explains rejections")]
fn check_decisions(world: &mut crate::World) {
    for (output, succeeds) in world.take::<Vec<(std::process::Output, bool)>>() {
        assert_eq!(output.status.success(), succeeds, "{output:?}");
        if !succeeds {
            assert!(String::from_utf8_lossy(&output.stderr).contains("Build from the repository root"), "{output:?}");
        }
    }
}

#[given("a relocated Matis binary and one source per supported parser")]
fn relocate(world: &mut crate::World) -> anyhow::Result<()> {
    let workspace = tempfile::tempdir()?;
    let root = workspace.path().join("repo");
    fs::create_dir(&root)?;
    let samples = [
        ("main.py", "def run():\n    return 1\n"),
        ("main.js", "function run() { return 1; }\n"),
        ("main.jsx", "function Run() { return <div />; }\n"),
        ("main.ts", "function run(): number { return 1; }\n"),
        ("main.tsx", "function Run() { return <div />; }\n"),
        ("Main.java", "class Main { int run() { return 1; } }\n"),
        ("main.kt", "fun run(): Int { return 1 }\n"),
        ("main.go", "package main\nfunc run() int { return 1 }\n"),
        ("main.rs", "fn run() -> i32 { 1 }\n"),
        ("main.ex", "defmodule Main do\n  def run(), do: 1\nend\n"),
    ];
    assert_eq!(samples.len(), SUPPORTED_LANGUAGES.len());
    for (name, source) in samples {
        fs::write(root.join(name), source)?;
    }
    fs::write(root.join("matis.json"), r#"{"maxFileLines":0}"#)?;
    let binary = workspace.path().join(format!("matis{}", std::env::consts::EXE_SUFFIX));
    fs::copy(env!("CARGO_BIN_EXE_matis"), &binary)?;
    world.put((
        workspace,
        root,
        binary,
        samples.map(|(name, _)| name.to_string()).into_iter().collect::<BTreeSet<_>>(),
    ));
    Ok(())
}

#[when("Matis checks the parser samples without a network manifest or installed grammars")]
fn check_samples(world: &mut crate::World) -> anyhow::Result<()> {
    use std::path::PathBuf;
    let (workspace, root, binary, _) = world.get::<(tempfile::TempDir, PathBuf, PathBuf, BTreeSet<String>)>();
    let cache = workspace.path().join("cache");
    let output = Command::new(binary)
        .current_dir(workspace.path())
        .env_clear()
        .env("HOME", workspace.path())
        .env("XDG_CACHE_HOME", &cache)
        .env("PATH", "")
        .env("TREE_SITTER_LANGUAGE_PACK_MANIFEST_URL", "http://127.0.0.1:1/parsers.json")
        .env("TREE_SITTER_LANGUAGE_PACK_LIBS_DIR", workspace.path().join("absent-parsers"))
        .args(["check", "--folder", root.to_str().unwrap(), "--format", "json"])
        .output()?;
    world.put((output, cache));
    Ok(())
}

#[then("every parser sample has only a file length finding and no parser cache is created")]
fn check_report(world: &mut crate::World) -> anyhow::Result<()> {
    use std::path::PathBuf;
    let (output, cache) = world.get::<(std::process::Output, PathBuf)>();
    let (_, _, _, samples) = world.get::<(tempfile::TempDir, PathBuf, PathBuf, BTreeSet<String>)>();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout)?;
    let findings = report["findings"].as_array().unwrap();
    assert!(findings.iter().all(|finding| finding["rule"] == "maxFileLines"), "{report}");
    let files: BTreeSet<_> = findings.iter().map(|finding| finding["subject"].as_str().unwrap()).collect();
    assert_eq!(files, samples.iter().map(String::as_str).collect());
    assert!(!cache.exists(), "analysis must not create a parser cache");
    Ok(())
}
