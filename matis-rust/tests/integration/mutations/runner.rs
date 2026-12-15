use super::{config::MutationConfig, digest, runner::MutationRunner};
use anyhow::Result;
use base64::{Engine, engine::general_purpose::STANDARD};
use cucumber::{given, then, when};
use serde_json::{Value, json};
use std::{fs, path::Path};

const ORIGINAL: &[u8] = b"# caf\xc3\xa9\r\nvalue = 1 < 2\r\n";
fn manifest() -> Value {
    let start = ORIGINAL.iter().position(|&ch| ch == b'<').unwrap();
    json!({"id": "mutation", "path": "source.py", "ruleId": "comparison.less-to-greater",
        "sourceHash": digest(ORIGINAL), "span": {"startByte": start, "endByte": start + 1, "startLine": 2},
        "originalBytes": STANDARD.encode(b"<"), "replacementBytes": STANDARD.encode(b">"),
        "originalText": "<", "replacement": ">"})
}
fn config(script: &str) -> MutationConfig {
    MutationConfig::from_value(&json!({"targets": {"unit": {"sources": ["source.py"],
        "command": ["python3", "-c", script], "timeoutSeconds": 1}}}))
    .unwrap()
}
fn records(root: &Path) -> Vec<Value> {
    fs::read_to_string(root.join("results")).unwrap().lines().map(|line| serde_json::from_str(line).unwrap()).collect()
}
fn project() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("source.py"), ORIGINAL).unwrap();
    root
}

struct Campaign {
    project: tempfile::TempDir,
    settings: MutationConfig,
    item: Value,
}
impl Campaign {
    fn root(&self) -> &Path {
        self.project.path()
    }
}

#[given("a mutation project with a UTF-8 comparison and CRLF lines")]
fn setup(world: &mut crate::World) {
    world.put(Campaign { project: project(), settings: config("pass"), item: manifest() });
}

#[given("the mutation command prints the edited source and checks the previous result was flushed")]
fn logging(world: &mut crate::World) {
    let script = "from pathlib import Path; import sys; p=Path('calls'); assert not p.exists() or len(Path('results').read_text().splitlines()) == 1; p.touch(); sys.stdout.buffer.write(Path('source.py').read_bytes()); sys.exit(5)";

    world.get_mut::<Campaign>().settings = config(script);
}

#[when(regex = r"^the mutation runner applies (\d+) edits? to (\S+)$")]
fn run(world: &mut crate::World, count: usize, name: String) -> Result<()> {
    let c = world.get::<Campaign>();
    let mut messages = vec![];
    let result = MutationRunner::new(c.root(), &c.settings)?.run_with_progress(
        &vec![c.item.clone(); count],
        &c.root().join(name),
        &mut |message| messages.push(message.to_owned()),
    );
    world.put(result);
    world.put(messages);
    Ok(())
}

#[then(regex = r"^the mutation runner counts (\d+) (\w+)$")]
fn summary(world: &mut crate::World, count: usize, outcome: String) {
    assert_eq!(world.get::<Result<Value>>().as_ref().unwrap(), &json!({outcome:count}));
}

#[then("the mutation runner leaves the original source bytes intact")]
fn original(world: &mut crate::World) -> Result<()> {
    assert_eq!(fs::read(world.get::<Campaign>().root().join("source.py"))?, ORIGINAL);
    Ok(())
}

#[then("the mutation runner records both edits independently with logs and restoration progress")]
fn logs(world: &mut crate::World) -> Result<()> {
    let root = world.get::<Campaign>().root();
    let output = root.join("results");
    let messages = world.get::<Vec<String>>();
    let results = records(root);
    assert_eq!(results.len(), 2);
    for (index, record) in results.iter().enumerate() {
        assert_eq!(record["targets"][0]["exitCode"], 5);
        let expected = String::from_utf8(ORIGINAL.to_vec())?.replace('<', ">");
        assert_eq!(fs::read(root.join(format!("results.logs/{index}-0.log")))?, expected.as_bytes());
    }
    assert!(fs::read_to_string(&output)?.starts_with("{\"manifestId\": \"mutation\", \"path\": "));
    assert_eq!(messages.iter().filter(|line| *line == "Source restored: source.py").count(), 2);
    assert!(messages.iter().any(|line| line.starts_with("Running target unit:")));
    assert!(messages.last().unwrap().starts_with("Completed 2 mutations"));

    Ok(())
}

#[when("the mutation runner repeats one edit with a new command")]
fn rerun(world: &mut crate::World) -> Result<()> {
    world.get_mut::<Campaign>().settings = config("print('new')");
    run(world, 1, "results".into())
}

#[then("the mutation runner replaces previous results and logs")]
fn refreshed(world: &mut crate::World) -> Result<()> {
    let root = world.get::<Campaign>().root();
    assert_eq!(records(root).len(), 1);
    assert_eq!(fs::read(root.join("results.logs/0-0.log"))?, b"new\n");
    Ok(())
}

#[given("the mutation target runs in the tests subdirectory")]
fn cwd(world: &mut crate::World) -> Result<()> {
    let c = world.get_mut::<Campaign>();
    fs::create_dir(c.root().join("tests"))?;
    c.settings = config("from pathlib import Path; assert Path('../source.py').is_file()");
    c.settings.targets["unit"].cwd = "tests".into();
    Ok(())
}

#[given("the mutation target command is missing")]
fn missing(world: &mut crate::World) {
    world.get_mut::<Campaign>().settings.targets["unit"].command = vec!["/matis-missing-command".into()];
}

#[then("the mutation target error names the missing executable")]
fn executable(world: &mut crate::World) {
    let root = world.get::<Campaign>().root();
    assert_eq!(
        records(root)[0]["targets"][0]["error"],
        "[Errno 2] No such file or directory: '/matis-missing-command'"
    );
}

#[given(regex = r"^the mutation manifest overrides (.+)$")]
fn override_item(world: &mut crate::World, change: String) -> Result<()> {
    let change: Value = serde_json::from_str(&change)?;
    world.get_mut::<Campaign>().item.as_object_mut().unwrap().extend(change.as_object().unwrap().clone());
    Ok(())
}

#[then(regex = r"^the mutation runner records an error starting with (.+)$")]
fn recorded_error(world: &mut crate::World, prefix: String) {
    assert!(records(world.get::<Campaign>().root())[0]["error"].as_str().unwrap().starts_with(&prefix));
}

#[given("the mutation project has no targets")]
fn no_targets(world: &mut crate::World) {
    world.get_mut::<Campaign>().settings = MutationConfig::default();
}

#[given(regex = r"^the mutation project has a (surviving|killing) target and a missing command$")]
fn pair(world: &mut crate::World, behavior: String) -> Result<()> {
    let script = if behavior == "surviving" { "pass" } else { "raise SystemExit(1)" };
    let target = |command: Vec<&str>| json!({"sources":["source.py"],"command":command,"timeoutSeconds":1});
    world.get_mut::<Campaign>().settings = MutationConfig::from_value(&json!({"targets":{
        "first":target(vec!["python3","-c",script]),"second":target(vec!["/matis-missing-command"])
    }}))?;
    Ok(())
}

#[then(regex = r"^the mutation runner records (\w+) followed by error$")]
fn execution_order(world: &mut crate::World, expected: String) {
    let records = records(world.get::<Campaign>().root());
    let executions = records[0]["targets"].as_array().unwrap();
    assert_eq!(executions[0]["outcome"], expected);
    assert_eq!(executions[1]["outcome"], "error");
}

#[given("the mutation project has previous results and a configuration file")]
fn existing(world: &mut crate::World) -> Result<()> {
    let root = world.get::<Campaign>().root();
    fs::write(root.join("matis.json"), b"{}")?;
    fs::write(root.join("results"), b"previous")?;
    Ok(())
}

#[given("a file blocks creation of the mutation log directory")]
fn blocked(world: &mut crate::World) -> Result<()> {
    fs::write(world.get::<Campaign>().root().join("results.logs"), b"not a directory")?;
    Ok(())
}

#[then("the mutation runner refuses to start the campaign")]
fn refused(world: &mut crate::World) {
    assert!(world.get::<Result<Value>>().is_err());
}

#[then("the mutation runner preserves previous results and configuration")]
fn preserved(world: &mut crate::World) -> Result<()> {
    let root = world.get::<Campaign>().root();
    assert_eq!(fs::read(root.join("results"))?, b"previous");
    assert_eq!(fs::read(root.join("matis.json"))?, b"{}");
    Ok(())
}

#[when(regex = r"^the mutation runner validates working directory (\S+)$")]
fn directory(world: &mut crate::World, cwd: String) {
    let c = world.get_mut::<Campaign>();
    c.settings.targets["unit"].cwd = cwd;
    let rejected = MutationRunner::new(c.root(), &c.settings).is_err();
    world.put(rejected);
}

#[then("the mutation working directory is rejected")]
fn invalid(world: &mut crate::World) {
    assert!(*world.get::<bool>());
}

#[cfg(unix)]
#[given("the mutation project links to an external source and log directory")]
fn outside(world: &mut crate::World) -> Result<()> {
    use std::os::unix::fs::symlink;
    let root = world.get::<Campaign>().root();
    let external = tempfile::tempdir()?;
    fs::write(external.path().join("source.py"), ORIGINAL)?;
    fs::write(external.path().join("0-0.log"), b"keep")?;
    symlink(external.path(), root.join("results.logs"))?;
    symlink(external.path().join("source.py"), root.join("link.py"))?;
    fs::create_dir(root.join("nested"))?;
    world.put(external);
    Ok(())
}

#[cfg(unix)]
#[when("the mutation runner retries with only the log file symlinked")]
fn linked_log(world: &mut crate::World) -> Result<()> {
    let root = world.get::<Campaign>().root();
    fs::remove_file(root.join("results.logs"))?;
    fs::create_dir(root.join("results.logs"))?;
    std::os::unix::fs::symlink(
        world.get::<tempfile::TempDir>().path().join("0-0.log"),
        root.join("results.logs/0-0.log"),
    )?;
    run(world, 1, "results".into())
}

#[then("the mutation runner preserves the external log")]
fn external_log(world: &mut crate::World) -> Result<()> {
    assert_eq!(fs::read(world.get::<tempfile::TempDir>().path().join("0-0.log"))?, b"keep");
    Ok(())
}

#[given(regex = r"^the mutation manifest uses source path (\S+)$")]
fn unsafe_source(world: &mut crate::World, path: String) {
    let c = world.get_mut::<Campaign>();
    c.item["path"] = if path == "absolute" { json!(c.root().join("source.py")) } else { json!(path) };
    c.settings.targets["unit"].sources = vec!["**".into()];
}

#[when("the mutation progress callback panics as a target starts")]
fn panic_and_retry(world: &mut crate::World) -> Result<()> {
    let root = world.get::<Campaign>().root();
    let settings = config("pass");
    let runner = MutationRunner::new(root, &settings)?;
    let interrupted = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        runner.run_with_progress(&[manifest()], &root.join("results"), &mut |message| {
            if message.starts_with("Running target") {
                panic!("interrupted progress");
            }
        })
    }));
    assert!(interrupted.is_err());
    assert_eq!(fs::read(root.join("source.py"))?, ORIGINAL);
    assert!(fs::read(root.join("results"))?.is_empty());

    let retry = runner.run(&[manifest()], &root.join("results"));
    drop(runner);
    world.put(retry);
    Ok(())
}

#[given("the mutation command replaces the source with a directory")]
fn sabotage(world: &mut crate::World) {
    world.get_mut::<Campaign>().settings = config(
        "from pathlib import Path; p=Path('source.py'); p.unlink(); p.mkdir(); Path('executed').write_text('once')",
    );
}

#[then("the mutation runner aborts after the first command without publishing results")]
fn aborted(world: &mut crate::World) -> Result<()> {
    let root = world.get::<Campaign>().root();
    assert!(world.get::<Result<Value>>().is_err());
    assert_eq!(fs::read_to_string(root.join("executed"))?, "once");
    assert!(fs::read(root.join("results"))?.is_empty());
    Ok(())
}

#[given("the mutation command imports a Python module with cached baseline bytecode")]
fn bytecode(world: &mut crate::World) -> Result<()> {
    let root = world.get::<Campaign>().root();
    assert!(
        std::process::Command::new("python3")
            .args(["-m", "py_compile", "source.py"])
            .current_dir(root)
            .status()?
            .success()
    );

    world.get_mut::<Campaign>().settings = config("import source; assert source.value is False");
    Ok(())
}
