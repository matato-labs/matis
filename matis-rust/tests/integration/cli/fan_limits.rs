use crate::support::cli::invoke;
use serde_json::{Value, json};
use std::fs;

use cucumber::{given, then, when};
#[given("CLI has Python imports from a to b and c and from b to c")]
fn imports(world: &mut crate::World) {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("a.py"), "import b\nimport c\n").unwrap();
    fs::write(root.path().join("b.py"), "import c\n").unwrap();
    fs::write(root.path().join("c.py"), "VALUE = 1\n").unwrap();
    world.put(root);
}
#[when(regex = r"^CLI checks zero fan and line limits with fan exclusions (.+)$")]
fn check(world: &mut crate::World, patterns: String) {
    let root = world.get::<tempfile::TempDir>();
    let patterns: Value = serde_json::from_str(&patterns).unwrap();
    fs::write(
        root.path().join("matis.json"),
        json!({"maxFanIn": 0, "maxFanOut": 0, "maxFileLines": 0, "fanExclude": patterns}).to_string(),
    )
    .unwrap();
    let output = invoke(&["check", "--folder", root.path().to_str().unwrap(), "--format", "json"]);
    world.put(output);
}
#[then(regex = r"^CLI reports fan counts for (all files|only a and c) without changing peer counts$")]
fn counts(world: &mut crate::World, scope: String) {
    let output = world.take::<std::process::Output>();
    assert_eq!(output.status.code(), Some(1), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(output.stderr.is_empty());
    let check: Value = serde_json::from_slice(&output.stdout).unwrap();
    let findings = check["findings"].as_array().unwrap();
    let fan: Vec<_> = findings
        .iter()
        .filter(|finding| matches!(finding["rule"].as_str(), Some("maxFanIn" | "maxFanOut")))
        .map(|finding| {
            (
                finding["subject"].as_str().unwrap(),
                finding["rule"].as_str().unwrap(),
                finding["actual"].as_u64().unwrap(),
            )
        })
        .collect();
    let mut expected = vec![("a.py", "maxFanOut", 2)];
    if scope == "all files" {
        expected.extend([("b.py", "maxFanIn", 1), ("b.py", "maxFanOut", 1)]);
    }
    expected.push(("c.py", "maxFanIn", 2));
    assert_eq!(fan, expected);
    world.put((check, expected.len()));
}
#[then("CLI still reports line counts for all three files and no other findings")]
fn lines(world: &mut crate::World) {
    let (check, count) = world.take::<(Value, usize)>();
    let findings = check["findings"].as_array().unwrap();
    let lines: Vec<_> = findings
        .iter()
        .filter(|finding| finding["rule"] == "maxFileLines")
        .map(|finding| finding["subject"].as_str().unwrap())
        .collect();
    assert_eq!(lines, ["a.py", "b.py", "c.py"], "exclusions must suppress only fan rules");
    assert_eq!(findings.len(), count + lines.len());
}
