//! Exercise clap through the real binary without touching the caller's database.
use crate::support::cli as cli_support;
use crate::support::project::Project;
use cli_support::invoke;
use std::{fs, process::Command};

#[test]
fn offline_graph_preserves_calls_and_metrics_without_reading_changed_sources() {
    let project = Project::new("def roast():\n    return 'secret bean'\n\ndef brew():\n    return roast()\n");
    let export = |args: &[&str]| {
        let result = Command::new(env!("CARGO_BIN_EXE_matis"))
            .current_dir(&project.root)
            .env("DATABASE_PATH", &project.database)
            .args(["graph", "html"])
            .args(args)
            .output()
            .unwrap();
        assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
        fs::read_to_string(project.root.join("matis.graph.html")).unwrap()
    };
    let original = export(&[]);
    fs::remove_file(project.root.join("brew.py")).unwrap();
    assert_eq!(export(&["--saved"]), original);
    assert!(!original.contains("secret bean"));
    let data = original.split_once(r#"<script type="application/json" id="graph-data">"#).unwrap().1;
    let data: serde_json::Value = serde_json::from_str(data.split_once("</script>").unwrap().0).unwrap();
    let nodes = data["nodes"].as_array().unwrap();
    let id = |name: &str| nodes.iter().position(|node| node["name"] == name).unwrap();
    assert_eq!(nodes[id("brew")]["parent"], id("brew.py"));
    assert_eq!(nodes[id("brew")]["metrics"]["fanOut"], 1);
    assert_eq!(data["edges"], serde_json::json!([[id("brew"), id("roast"), "CALLS", 1]]));
}

#[cfg(unix)] // Windows does not permit angle brackets in paths.
#[test]
fn offline_graph_escapes_paths_and_omits_test_files() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("test_hidden.py"), "def hidden(): pass").unwrap();
    fs::create_dir(root.join("<")).unwrap();
    fs::create_dir(root.join("</script>")).unwrap();
    fs::write(root.join("</script>/safe.py"), "def safe(): pass").unwrap();
    let output = root.join("export.html");
    let result = invoke(&["graph", "html", "-f", root.to_str().unwrap(), "-o", output.to_str().unwrap()]);
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    let html = fs::read_to_string(output).unwrap();
    assert!(!html.contains("</script>/safe.py"));
    assert!(html.contains(r"\u003c/script>/safe.py"));
    assert!(!html.contains("test_hidden.py"));
}

#[test]
fn representative_commands_offer_generated_help_without_side_effects() {
    // The schema unit tests cover every command; keep process routing and stream checks here.
    for path in ["", "mutations run", "graph source"] {
        let mut args: Vec<_> = path.split_whitespace().collect();
        args.push("--help");
        let result = invoke(&args);
        assert_eq!(result.status.code(), Some(0), "{path}");
        assert!(result.stderr.is_empty(), "{path}");
        let help = String::from_utf8(result.stdout).unwrap();
        assert!(help.contains("Usage:"), "{path}: {help}");
        assert!(help.contains("--help"), "{path}: {help}");
    }
}

#[test]
fn syntax_errors_exit_two_before_opening_a_database() {
    for args in [
        vec![],
        vec!["check", "--format", "xml"],
        vec!["graph", "find", "brew", "--limit", "0"],
        vec!["graph", "context", "brew", "--relations", "INVALID"],
    ] {
        let result = invoke(&args);
        assert_eq!(result.status.code(), Some(2), "{args:?}");
        assert!(result.stdout.is_empty(), "{args:?}");
        assert!(!result.stderr.is_empty(), "{args:?}");
    }
}

#[test]
fn rules_bypass_the_filesystem_and_database() {
    let output = invoke(&["mutations", "--folder", "/does-not-exist", "--rules", "--saved"]);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let payload: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(payload["rules"].is_array());
}
