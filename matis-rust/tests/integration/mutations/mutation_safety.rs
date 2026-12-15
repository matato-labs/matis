//! Regression tests for mutation output preservation and the analysis lock boundary.
use cucumber::{given, then, when};
use matis::mutations::{config::MutationConfig, digest, runner::MutationRunner};
use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

const SOURCE: &[u8] = b"value = 1 < 2\n";

fn config() -> MutationConfig {
    MutationConfig::from_value(&json!({"targets": {"unit": {
        "sources": ["source.py"], "command": ["python3", "-c", "print('ok')"]
    }}}))
    .unwrap()
}

fn manifest() -> Value {
    json!({"id": "m", "path": "source.py", "ruleId": "comparison.less-to-greater",
        "sourceHash": digest(SOURCE), "span": {"startByte": 10, "endByte": 11, "startLine": 1},
        "originalBytes": "PA==", "replacementBytes": "Pg==", "originalText": "<", "replacement": ">"})
}

fn command(root: &Path, output: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_matis"));
    command.args(["mutations", "run", "--folder"]).arg(root).args(["--target", "unit", "--output", output]);
    command.env("DATABASE_PATH", root.join("database.sqlite"));
    command
}

fn project_config(root: &Path, rules: Value, script: &str) {
    fs::write(
        root.join("matis.json"),
        serde_json::to_vec(&json!({"mutations": {"rules": rules, "targets": {"unit": {
            "sources": ["source.py"], "command": ["python3", "-c", script], "timeoutSeconds": 5
        }}}}))
        .unwrap(),
    )
    .unwrap();
}

#[given("a mutation campaign project with a comparison")]
fn setup(world: &mut crate::World) {
    let project = tempfile::tempdir().unwrap();
    fs::write(project.path().join("source.py"), SOURCE).unwrap();
    world.put(project);
}
fn root(world: &crate::World) -> &Path {
    world.get::<tempfile::TempDir>().path()
}

#[given("two mutation targets cover the same comparison")]
fn overlap(world: &mut crate::World) {
    let root = root(world);
    let target = |script: &str| {
        json!({
            "sources": ["source.py"], "command": ["python3", "-c", script], "timeoutSeconds": 5
        })
    };
    fs::write(
        root.join("matis.json"),
        serde_json::to_vec(&json!({"mutations": {
            "rules": ["comparison.less-to-greater"],
            "targets": {
                "unit": target("print('selected')"),
                "unselected": target("raise RuntimeError('unselected target ran')")
            }
        }}))
        .unwrap(),
    )
    .unwrap();
}

#[when(regex = r"^the selected mutation target writes to (\S+)$")]
fn selected(world: &mut crate::World, name: String) {
    world.put(command(root(world), &name).output().unwrap());
}

#[then("only the selected mutation target runs and restores the source")]
fn selected_only(world: &mut crate::World) {
    let root = root(world);
    let output = world.get::<std::process::Output>();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let results = fs::read_to_string(root.join("results")).unwrap();
    let results: Vec<Value> = results.lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0]["outcome"], "survived");
    assert_eq!(results[0]["targets"].as_array().unwrap().len(), 1);
    assert_eq!(results[0]["targets"][0]["name"], "unit");
    assert_eq!(fs::read(root.join("source.py")).unwrap(), SOURCE);
}

#[when("the mutation candidates are saved before the source changes")]
fn save(world: &mut crate::World) {
    let root = root(world);
    let database = root.join("database.sqlite");
    matis::bootstrap::migrate_database(Some(&database)).unwrap();
    let artifact = matis::indexer::analyze_repository(root).unwrap();
    matis::bootstrap::repository_service(Some(&database)).unwrap().save_folder(root, &artifact).unwrap();
}

#[then("saved mutation reports and runs reject stale candidates but live runs succeed")]
fn stale(world: &mut crate::World) {
    let root = root(world);
    let database = root.join("database.sqlite");
    for source in [SOURCE, b"value = 3 < 4\n".as_slice()] {
        fs::write(root.join("source.py"), source).unwrap();
        assert_saved_cli_uses_saved_candidates(root, &database, source);
    }
    let live = command(root, "live-results").output().unwrap();
    assert!(live.status.success(), "{}", String::from_utf8_lossy(&live.stderr));
}

fn assert_saved_cli_uses_saved_candidates(root: &Path, database: &Path, source: &[u8]) {
    for run in [false, true] {
        let mut saved = Command::new(env!("CARGO_BIN_EXE_matis"));
        saved.args(["mutations", "--saved", "--folder"]).arg(root).env("DATABASE_PATH", database);
        if run {
            saved.args(["run", "--target", "unit", "--output", "saved-results"]);
        }
        let output = saved.output().unwrap();
        let error = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.success(), source == SOURCE, "{error}");
        if source != SOURCE {
            assert!(error.contains("Stale or invalid mutation candidate"), "{error}");
        }
        assert_eq!(fs::read(root.join("source.py")).unwrap(), source);
    }
}

#[given("an unselected mutation source has no candidate")]
fn unselected(world: &mut crate::World) {
    fs::write(root(world).join("unselected.py"), b"value = 42\n").unwrap();
}

#[when(regex = r"^the mutation API writes (empty|mapped|unmapped) results to (\S+)$")]
fn api(world: &mut crate::World, mapping: String, name: String) {
    let root = root(world);
    let settings = if mapping == "unmapped" { MutationConfig::default() } else { config() };
    let runner = MutationRunner::new(root, &settings).unwrap();
    assert!(MutationRunner::new(root, &settings).is_err());
    let mutations = if mapping == "empty" { vec![] } else { vec![manifest()] };
    let rejected = runner.run(&mutations, &root.join(name)).is_err();
    drop(runner);
    world.put(rejected);
}

#[then("the mutation API refuses the output path")]
fn rejected(world: &mut crate::World) {
    assert!(*world.get::<bool>());
}

#[then("both mutation source files remain unchanged")]
fn preserved(world: &mut crate::World) {
    assert_eq!(fs::read(root(world).join("source.py")).unwrap(), SOURCE);
    assert_eq!(fs::read(root(world).join("unselected.py")).unwrap(), b"value = 42\n");
}

#[cfg(unix)]
#[given("mutation analysis ignores the source and an aliased source directory")]
fn ignored(world: &mut crate::World) {
    let root = root(world);
    fs::create_dir(root.join("ignored")).unwrap();
    fs::write(root.join("source.py"), SOURCE).unwrap();
    fs::write(root.join("ignored/source.py"), SOURCE).unwrap();
    fs::write(root.join(".matisignore"), "source.py\nignored/\n").unwrap();
    std::os::unix::fs::symlink("ignored", root.join("alias")).unwrap();
    project_config(root, json!([]), "pass");
}

#[then("the mutation command refuses to overwrite a source")]
fn refused(world: &mut crate::World) {
    let result = world.get::<std::process::Output>();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("cannot overwrite source"));
}

#[then(regex = r"^the ignored mutation source (\S+) is intact without logs$")]
fn no_logs(world: &mut crate::World, output: String) {
    let root = root(world);
    assert_eq!(fs::read(root.join(&output)).unwrap(), SOURCE);
    assert!(!root.join(format!("{output}.logs")).exists());
}

#[given("a nested mutation project")]
fn nested(world: &mut crate::World) {
    let root = root(world);
    let sub = root.join("sub");
    fs::create_dir(&sub).unwrap();
    for directory in [root, sub.as_path()] {
        fs::write(directory.join("source.py"), SOURCE).unwrap();
        project_config(directory, json!([]), "pass");
    }
}

#[when(regex = r"^a mutation runner holds the (parent|child) project during a competing start$")]
fn compete(world: &mut crate::World, which: String) {
    let root = root(world);
    let sub = root.join("sub");
    let (held, competing) = if which == "parent" { (root, sub.as_path()) } else { (sub.as_path(), root) };
    let settings = config();
    let runner = MutationRunner::new(held, &settings).unwrap();
    assert!(MutationRunner::new(competing, &settings).is_err());
    let result = command(competing, "results").output().unwrap();
    drop(runner);
    assert!(MutationRunner::new(competing, &settings).is_ok());
    world.put(result);
}

#[then("the competing mutation command stops before analysis")]
fn lock_error(world: &mut crate::World) {
    let result = world.get::<std::process::Output>();
    assert!(!result.status.success());
    let error = String::from_utf8_lossy(&result.stderr);
    assert!(error.contains("project is locked"), "{error}");
    assert!(!error.contains("Analyzing source files"), "{error}");
}

#[then("neither nested mutation project produces results or changes source")]
fn intact(world: &mut crate::World) {
    for dir in [root(world).to_path_buf(), root(world).join("sub")] {
        assert!(!dir.join("results").exists());
        assert_eq!(fs::read(dir.join("source.py")).unwrap(), SOURCE);
    }
}

#[cfg(unix)]
#[given("the mutation results path links to an existing file")]
fn link(world: &mut crate::World) {
    let root = root(world);
    fs::write(root.join("keep.txt"), b"keep").unwrap();
    std::os::unix::fs::symlink(root.join("keep.txt"), root.join("results")).unwrap();
}

#[then("the mutation results link and destination are preserved")]
fn linked(world: &mut crate::World) {
    let root = root(world);
    assert_eq!(fs::read(root.join("keep.txt")).unwrap(), b"keep");
    assert!(root.join("results").is_symlink());
}

#[given(regex = r"^mutation project rules are (empty|enabled)$")]
fn rules(world: &mut crate::World, selection: String) {
    let rules = if selection == "empty" { json!([]) } else { json!(["comparison.less-to-greater"]) };
    project_config(root(world), rules, "pass");
}

#[given(regex = r"^mutation results and logs are hard links to (\S+) and (\S+)$")]
fn hardlinks(world: &mut crate::World, result_link: String, log_link: String) {
    let root = root(world);
    fs::write(root.join("matis.json"), b"{}\n").unwrap();
    fs::create_dir(root.join("results.logs")).unwrap();
    fs::hard_link(root.join(result_link), root.join("results")).unwrap();
    fs::hard_link(root.join(log_link), root.join("results.logs/0-0.log")).unwrap();
}

#[when("the mutation API runs twice with the same runner")]
fn twice(world: &mut crate::World) {
    let root = root(world);
    let settings = config();
    let runner = MutationRunner::new(root, &settings).unwrap();
    assert_preserved_run(&runner, root);
    assert_preserved_run(&runner, root);
}

#[then("the mutation rerun preserves source and configuration")]
fn originals(world: &mut crate::World) {
    assert_eq!(fs::read(root(world).join("source.py")).unwrap(), SOURCE);
    assert_eq!(fs::read(root(world).join("matis.json")).unwrap(), b"{}\n");
}

fn assert_preserved_run(runner: &MutationRunner<'_>, root: &Path) {
    assert_eq!(runner.run(&[manifest()], &root.join("results")).unwrap(), json!({"survived": 1}));
    assert_eq!(fs::read(root.join("source.py")).unwrap(), SOURCE);
    assert_eq!(fs::read(root.join("matis.json")).unwrap(), b"{}\n");
    assert_eq!(fs::read(root.join("results.logs/0-0.log")).unwrap(), b"ok\n");
    let result: Value = serde_json::from_slice(&fs::read(root.join("results")).unwrap()).unwrap();
    assert_eq!(result["outcome"], "survived");
}

struct Process(Child);
impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn await_ready(process: &mut Process, root: &Path) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !root.join("ready").exists() {
        assert!(process.0.try_wait().unwrap().is_none(), "runner exited before command");
        assert!(Instant::now() < deadline, "runner readiness timeout");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[given("two sibling mutation projects")]
fn siblings(world: &mut crate::World) {
    let first_root = root(world).join("first");
    let second_root = root(world).join("second");
    for root in [&first_root, &second_root] {
        fs::create_dir(root).unwrap();
        fs::write(root.join("source.py"), SOURCE).unwrap();
    }

    project_config(&second_root, json!(["comparison.less-to-greater"]), "pass");
}

#[given(regex = r"^an active mutation command pauses in project (\S+)$")]
fn pause(world: &mut crate::World, folder: String) {
    let dir = root(world).join(folder);
    let root = dir.as_path();
    project_config(
        root,
        json!(["comparison.less-to-greater"]),
        "from pathlib import Path; import time; Path('ready').touch()\nwhile not Path('release').exists(): time.sleep(0.01)",
    );
    let mut first = Process(command(root, "first").stdout(Stdio::null()).stderr(Stdio::inherit()).spawn().unwrap());
    await_ready(&mut first, root);
    assert_ne!(fs::read(root.join("source.py")).unwrap(), SOURCE);

    world.put(first);
}

#[when("a mutation campaign starts in the sibling project")]
fn concurrent(world: &mut crate::World) {
    world.put(command(&root(world).join("second"), "results").output().unwrap());
}

#[then("the sibling mutation campaign completes while the first source is still edited")]
fn independent(world: &mut crate::World) {
    let first_root = root(world).join("first");
    let second_root = root(world).join("second");
    let second = world.get::<std::process::Output>();
    assert!(second.status.success(), "{}", String::from_utf8_lossy(&second.stderr));
    let mut first = world.take::<Process>();

    assert!(first.0.try_wait().unwrap().is_none());
    assert_ne!(fs::read(first_root.join("source.py")).unwrap(), SOURCE);
    assert_eq!(fs::read(second_root.join("source.py")).unwrap(), SOURCE);
    fs::write(first_root.join("release"), b"").unwrap();
    assert!(first.0.wait().unwrap().success());
    assert_eq!(fs::read(first_root.join("source.py")).unwrap(), SOURCE);
}

#[then("the active mutation project stays locked through restoration")]
fn locked(world: &mut crate::World) {
    let root = root(world);
    assert!(!root.join("second").exists());
    let settings = config();
    assert!(MutationRunner::new(&root.join("."), &settings).is_err());
    assert_ne!(fs::read(root.join("source.py")).unwrap(), SOURCE);
}

#[when("the paused mutation command finishes")]
fn release(world: &mut crate::World) {
    let mut first = world.take::<Process>();
    let root = root(world);
    fs::write(root.join("release"), b"").unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(status) = first.0.try_wait().unwrap() {
            assert!(status.success());
            break;
        }
        assert!(Instant::now() < deadline, "runner restoration timeout");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(fs::read(root.join("source.py")).unwrap(), SOURCE);
}

#[then("a new mutation campaign succeeds after restoration")]
fn rerun(world: &mut crate::World) {
    let root = root(world);
    let rerun = command(root, "second").output().unwrap();
    assert!(rerun.status.success(), "{}", String::from_utf8_lossy(&rerun.stderr));
    let result: Value = serde_json::from_slice(&fs::read(root.join("second")).unwrap()).unwrap();
    assert_eq!(result["outcome"], "survived");
    assert_eq!(fs::read(root.join("source.py")).unwrap(), SOURCE);
}
