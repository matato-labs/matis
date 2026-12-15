use super::*;
use crate::mutations::{digest, report::build_mutation_report};

use cucumber::{given, then, when};
use tempfile::TempDir;
const SOURCE: &[u8] = "# café\r\ndef brew(a):\r\n    return (a + 2) * 3\r\n".as_bytes();

#[given("CLI has a multilingual project with ignore files and one enabled arithmetic rule")]
fn multilingual(world: &mut crate::World) -> Result<()> {
    let root = tempfile::tempdir()?;
    let path = root.path().join("brew.py");
    std::fs::write(&path, SOURCE)?;
    std::fs::create_dir(root.path().join("nested"))?;
    for (name, content) in [
        ("a.js", "function brew(a) { return a + 2; }\n"),
        ("nested/z.rs", "fn brew(a: i32) -> i32 { a + 2 }\n"),
        (".gitignore", "git_ignored.py\n"),
        (".matisignore", "matis_ignored.py\n"),
        ("nested/.gitignore", "skip.py\n"),
        ("git_ignored.py", "x = 1 + 2\n"),
        ("matis_ignored.py", "x = 1 + 2\n"),
        ("nested/skip.py", "x = 1 + 2\n"),
        ("unsupported.txt", "x = 1 + 2\n"),
    ] {
        std::fs::write(root.path().join(name), content)?;
    }
    let config = config::MutationConfig { rules: vec!["arithmetic.add-to-subtract".into()], ..Default::default() };
    std::fs::write(root.path().join("matis.json"), serde_json::to_vec(&json!({"mutations": config}))?)?;
    world.put(root);
    world.put(config);
    Ok(())
}

#[when("CLI discovers live mutation candidates")]
fn discover(world: &mut crate::World) -> Result<()> {
    let root = world.get::<TempDir>();
    let artifact = crate::indexer::analyze_repository(root.path())?;
    let full_report = crate::metrics::report::build_artifact_report(&artifact)?;
    let live = collect_candidates(root.path())?;
    world.put((artifact, full_report, live));
    Ok(())
}

type Discovery = (Value, Value, Vec<Value>);
#[then("CLI finds the same four candidates in the index and full report")]
fn found(world: &mut crate::World) {
    let (artifact, full_report, live) = world.get::<Discovery>();
    assert_eq!(json!(live), artifact["mutationCandidates"]);
    assert_eq!(json!(live), full_report["mutationCandidates"]);
    assert_eq!(
        live.iter().map(|item| item["path"].as_str().unwrap()).collect::<Vec<_>>(),
        ["a.js", "brew.py", "brew.py", "nested/z.rs"]
    );
    assert_eq!(live[1]["sourceHash"], digest(SOURCE));
}
#[then("CLI lists three enabled mutations without creating a database")]
fn live_report(world: &mut crate::World) -> Result<()> {
    let root = world.get::<TempDir>();
    let (_, full_report, _) = world.get::<Discovery>();
    let config = world.get::<config::MutationConfig>();
    let expected = build_mutation_report(root.path(), full_report, config)?;
    assert_eq!(expected["mutations"].as_array().unwrap().len(), 3);
    let options = super::tests::options(&["--folder".into(), root.path().to_string_lossy().into_owned()])?;
    assert_eq!(output(&options)?, expected);
    let db = root.path().join("graph.sqlite");
    assert!(!db.exists());
    world.put(expected);
    world.put(options);
    Ok(())
}

#[when("CLI saves the mutation project")]
fn save(world: &mut crate::World) -> Result<()> {
    let root = world.get::<TempDir>();
    let (artifact, _, _) = world.get::<Discovery>();
    let db = root.path().join("graph.sqlite");
    crate::bootstrap::migrate_database(Some(&db))?;
    let mut service = crate::bootstrap::repository_service(Some(&db))?;
    service.save_folder(root.path(), artifact)?;
    let saved = service.saved_folder_candidates(root.path())?;
    let project = service.list()?.remove(0);
    let report = service.report(&project.name)?;
    world.put((saved, report));
    Ok(())
}

#[then("CLI saved candidates and both saved reports match live results without changing the source")]
fn saved_report(world: &mut crate::World) -> Result<()> {
    let root = world.get::<TempDir>();
    let config = world.get::<config::MutationConfig>();
    let expected = world.get::<Value>();
    let (_, _, live) = world.get::<Discovery>();
    let (saved, report) = world.get::<(Vec<Value>, Value)>();
    assert_eq!(saved, live);
    assert_eq!(&build_candidate_report(root.path(), saved, config)?, expected);
    assert_eq!(&build_mutation_report(root.path(), report, config)?, expected);
    assert_eq!(std::fs::read(root.path().join("brew.py"))?, SOURCE);
    Ok(())
}

#[when("CLI project replaces brew.py")]
fn replace(world: &mut crate::World) -> Result<()> {
    std::fs::write(world.get::<TempDir>().path().join("brew.py"), b"# changed\n")?;
    Ok(())
}

#[then("CLI rejects stale candidates but can list two live mutations")]
fn stale(world: &mut crate::World) -> Result<()> {
    let root = world.get::<TempDir>();
    let (saved, _) = world.get::<(Vec<Value>, Value)>();
    let options = world.get::<Options>();
    let error = build_candidate_report(root.path(), saved, &config::MutationConfig::default()).unwrap_err();
    assert!(error.to_string().starts_with("Stale or invalid mutation candidate"));
    assert_eq!(output(options)?["mutations"].as_array().unwrap().len(), 2);
    Ok(())
}

#[given("CLI has an empty mutation project")]
fn empty(world: &mut crate::World) {
    world.put(tempfile::tempdir().unwrap());
}
#[then("CLI finds no candidates and rejects a missing repository")]
fn absent(world: &mut crate::World) {
    let root = world.get::<TempDir>();
    assert!(collect_candidates(root.path()).unwrap().is_empty());
    let missing = root.path().join("missing");
    assert!(collect_candidates(&missing).unwrap_err().to_string().starts_with("Repository does not exist:"));
}
#[when("CLI project has a non-UTF8 ignore file")]
fn bad_ignore(world: &mut crate::World) -> Result<()> {
    let root = world.get::<TempDir>();
    std::fs::write(root.path().join(".gitignore"), b"\xff")?;
    Ok(())
}
#[then("CLI candidate discovery fails")]
fn failed(world: &mut crate::World) {
    assert!(collect_candidates(world.get::<TempDir>().path()).is_err());
}
#[when("CLI project also specifies an unknown mutation rule")]
fn unknown(world: &mut crate::World) -> Result<()> {
    let root = world.get::<TempDir>();
    std::fs::write(root.path().join("matis.json"), r#"{"mutations":{"rules":["unknown"]}}"#)?;
    Ok(())
}
#[then("CLI reports the unknown rule before reading saved or live candidates")]
fn priority(world: &mut crate::World) -> Result<()> {
    let root = world.get::<TempDir>();
    for saved in [false, true] {
        let mut args = vec!["--folder".into(), root.path().to_string_lossy().into_owned()];
        if saved {
            args.push("--saved".into());
        }
        assert!(output(&super::tests::options(&args)?).unwrap_err().to_string().contains("Unknown mutation rule"));
    }
    Ok(())
}
