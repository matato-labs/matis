//! Re-enter the test executable as a real mutation target, without installing a helper binary.
use std::{
    env, fs,
    io::{self, Write},
    path::Path,
    process::{self, Command},
    thread,
    time::{Duration, Instant},
};

const FLAG: &str = "--mutation-test-target";

pub fn command(action: &str) -> Vec<String> {
    vec![env::current_exe().unwrap().into_os_string().into_string().unwrap(), FLAG.into(), action.into()]
}

pub(super) fn run_if_requested() {
    let mut args = env::args_os().skip(1);
    if args.next().as_deref() != Some(FLAG.as_ref()) {
        return;
    }
    let action = args.next().unwrap();
    run_target(action.to_str().unwrap());
    process::exit(0);
}

fn run_target(action: &str) {
    match action {
        "pass" => println!("ok"),
        "fail" => process::exit(1),
        "log-edit" => log_edit(),
        "new-log" => println!("new"),
        "check-cwd" => assert!(Path::new("../source.rs").is_file()),
        "block-restore" => {
            fs::remove_file("source.rs").unwrap();
            fs::create_dir("source.rs").unwrap();
            fs::write("executed", "once").unwrap();
        }
        "check-cache" => check_cache(),
        _ => run_process_target(action),
    }
}

fn run_process_target(action: &str) {
    match action {
        "pause" => {
            fs::write("ready", []).unwrap();
            wait_for("release");
        }
        "sleep" => sleep_with_pid("ready"),
        "descendant" => sleep_with_pid("child.pid"),
        "spawn-exit" => spawn_descendant(false),
        "spawn-wait" => spawn_descendant(true),
        _ => panic!("Unknown mutation target: {action:?}"),
    }
}

fn log_edit() {
    if Path::new("calls").exists() {
        assert_eq!(fs::read_to_string("results").unwrap().lines().count(), 1);
    }
    fs::write("calls", []).unwrap();
    io::stdout().lock().write_all(&fs::read("source.rs").unwrap()).unwrap();
    process::exit(5);
}

fn check_cache() {
    let cache = fs::canonicalize(env::var_os("PYTHONPYCACHEPREFIX").unwrap()).unwrap();
    assert!(!cache.starts_with(env::current_dir().unwrap()));
    assert!(fs::read_dir(&cache).unwrap().next().is_none());
    assert_eq!(env::var("PYTHONDONTWRITEBYTECODE").unwrap(), "1");
    fs::write("cache-path", cache.to_str().unwrap()).unwrap();
}

fn wait_for(marker: &str) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !Path::new(marker).exists() {
        assert!(Instant::now() < deadline, "Timed out waiting for {marker}");
        thread::sleep(Duration::from_millis(10));
    }
}

fn sleep_with_pid(marker: &str) {
    // The observer can signal the process as soon as it sees the marker.
    fs::write("pid.tmp", process::id().to_string()).unwrap();
    fs::rename("pid.tmp", marker).unwrap();
    thread::sleep(Duration::from_secs(60));
}

#[expect(clippy::zombie_processes, reason = "the parent must exit before its child to test process group cleanup")]
fn spawn_descendant(wait: bool) {
    let mut child = Command::new(env::current_exe().unwrap()).args([FLAG, "descendant"]).spawn().unwrap();
    wait_for("child.pid");
    // The runner must clean up the entire group, even when the parent exits first.
    if wait {
        child.wait().unwrap();
    }
}
