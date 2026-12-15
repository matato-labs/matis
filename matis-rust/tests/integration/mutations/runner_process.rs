//! Real subprocess tests keep signals isolated from the Rust test harness.
use super::{config::MutationConfig, digest, runner::MutationRunner};
use crate::scenarios::mutation_target::command as target_command;
use anyhow::Result;
use cucumber::{given, then, when};
use serde_json::json;
use std::{
    fs,
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

const SOURCE: &[u8] = b"const VALUE: bool = 1 < 2;\n";

fn settings(action: &str) -> MutationConfig {
    MutationConfig::from_value(&json!({"targets": {"unit": {"sources": ["source.rs"],
        "command": target_command(action), "timeoutSeconds": 1}}}))
    .unwrap()
}
fn item() -> serde_json::Value {
    let start = SOURCE.iter().position(|&b| b == b'<').unwrap();
    json!({"id": "m", "path": "source.rs", "ruleId": "comparison.less-to-greater",
        "sourceHash": digest(SOURCE), "span": {"startByte": start, "endByte": start + 1, "startLine": 1},
        "originalBytes": "PA==", "replacementBytes": "Pg==", "originalText": "<", "replacement": ">"})
}
#[cfg(unix)]
fn stopped(pid: i32) -> bool {
    let state = Command::new("ps").args(["-o", "stat=", "-p", &pid.to_string()]).output().unwrap();
    let state = String::from_utf8_lossy(&state.stdout);
    state.trim().is_empty() || state.trim().starts_with('Z')
}
fn await_file(path: &Path) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !path.exists() {
        assert!(Instant::now() < deadline, "Readiness timeout: {}", path.display());
        std::thread::sleep(Duration::from_millis(10));
    }
}
#[cfg(unix)]
fn await_stopped(pid: i32) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !stopped(pid) {
        if Instant::now() > deadline {
            unsafe {
                libc::kill(pid, libc::SIGKILL);
            }
            panic!("Child {pid} still executing");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}
fn await_exit(child: &mut std::process::Child) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(status) = child.try_wait()? {
            assert!(status.success());
            return Ok(());
        }
        if Instant::now() > deadline {
            child.kill()?;
            panic!("Signal restoration timed out");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[given("a mutation subprocess project")]
fn project(world: &mut crate::World) -> Result<()> {
    let dir = tempfile::tempdir()?;
    fs::write(dir.path().join("source.rs"), SOURCE)?;
    world.put(dir);
    Ok(())
}

#[cfg(unix)]
#[when(regex = r"^the mutation command starts a child and (exits|times out)$")]
fn spawn(world: &mut crate::World, behavior: String) -> Result<()> {
    let action = if behavior == "exits" { "spawn-exit" } else { "spawn-wait" };
    let root = world.get::<tempfile::TempDir>().path();
    let result = MutationRunner::new(root, &settings(action))?.run(&[item()], &root.join("results"))?;

    world.put(result);
    Ok(())
}

#[cfg(unix)]
#[then(regex = r"^the mutation process group stops with outcome (\w+)$")]
fn cleanup(world: &mut crate::World, expected: String) -> Result<()> {
    assert_eq!(world.get::<serde_json::Value>(), &json!({expected:1}));
    let root = world.get::<tempfile::TempDir>().path();
    let pid: i32 = fs::read_to_string(root.join("child.pid"))?.parse()?;
    await_stopped(pid);
    assert_eq!(fs::read(root.join("source.rs"))?, SOURCE);
    Ok(())
}

#[cfg(unix)]
fn interrupted_runner(root: &Path, signal: i32) -> Result<()> {
    let mut before: libc::sigaction = unsafe { std::mem::zeroed() };
    unsafe {
        libc::sigaction(signal, std::ptr::null(), &mut before);
    }
    let mut config = settings("sleep");
    config.targets["unit"].timeout_seconds = 60.into();
    let error = MutationRunner::new(root, &config)?.run(&[item()], &root.join("results")).unwrap_err();
    assert!(error.to_string().contains("interrupted"));
    let mut after: libc::sigaction = unsafe { std::mem::zeroed() };
    unsafe {
        libc::sigaction(signal, std::ptr::null(), &mut after);
    }
    assert_eq!(before.sa_sigaction, after.sa_sigaction);
    assert_eq!(fs::read(root.join("source.rs"))?, SOURCE);
    Ok(())
}

#[cfg(unix)]
#[when(regex = r"^the active mutation runner receives (SIGINT|SIGTERM)$")]
fn interrupt(world: &mut crate::World, name: String) -> Result<()> {
    let signal = if name == "SIGINT" { libc::SIGINT } else { libc::SIGTERM };
    if let Some(root) = std::env::var_os("MATIS_RUNNER_SIGNAL_CHILD") {
        return interrupted_runner(Path::new(&root), signal);
    }
    let root = world.get::<tempfile::TempDir>().path();
    // Re-enter only this example so the signal cannot interrupt the parent harness.
    let mut child = Command::new(std::env::current_exe()?)
        .arg("--name")
        .arg(format!("^Restore a mutation after {name}$"))
        .env("MATIS_RUNNER_SIGNAL_CHILD", root)
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()?;
    await_file(&root.join("ready"));
    assert_ne!(fs::read(root.join("source.rs"))?, SOURCE);
    unsafe {
        libc::kill(child.id() as i32, signal);
    }
    await_exit(&mut child)
}

#[cfg(unix)]
#[then("the mutation runner restores its handlers and source without recording a result")]
fn restored(world: &mut crate::World) -> Result<()> {
    if std::env::var_os("MATIS_RUNNER_SIGNAL_CHILD").is_some() {
        return Ok(());
    }
    let root = world.get::<tempfile::TempDir>().path();
    let pid: i32 = fs::read_to_string(root.join("ready"))?.parse()?;
    assert!(stopped(pid));
    assert_eq!(fs::read(root.join("source.rs"))?, SOURCE);
    assert!(fs::read(root.join("results"))?.is_empty());
    Ok(())
}
