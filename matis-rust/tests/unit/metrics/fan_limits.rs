use crate::World;
use cucumber::{given, then, when};
use matis::metrics::{
    check::build_check,
    config::{validate_config, validate_project_config},
};
use serde_json::{Value, json};

fn node(path: &str, level: &str, (incoming, outgoing): (u32, u32)) -> Value {
    json!({"subject": path, "path": path, "kind": level, "level": level, "line": 1,
        "metrics": {"fanIn": incoming, "fanOut": outgoing, "lineCount": 701,
            "transitiveChangeImpact": 2, "instability": 0.5}})
}

fn report(nodes: Vec<Value>) -> Value {
    json!({"nodes": nodes, "summary": {"circularImportGroups": 0}, "circularImports": [], "diagnostics": []})
}

#[given("a metrics module with 31 incoming and 21 outgoing dependencies")]
fn module(world: &mut World) {
    world.put(report(vec![node("src", "module", (31, 21))]));
}

#[given("a metrics dependency from src/a.py to src/b.py")]
fn peers(world: &mut World) {
    use matis::metrics::dependency_metrics::dependency_metrics;
    let metrics = dependency_metrics(&json!({"nodes": ["src/a.py", "src/b.py"], "edges": [
        {"sourceStableKey": "src/a.py", "targetStableKey": "src/b.py"}
    ]}));
    let nodes = metrics
        .into_iter()
        .map(|(path, metrics)| {
            let mut node = node(&path, "file", (0, 0));
            node["metrics"] = metrics;
            node
        })
        .collect();
    world.put(report(nodes));
}

#[then("metrics reports only one incoming dependency for src/b.py")]
fn count(world: &mut World) {
    let check = world.get::<Findings>();
    let check = &check.0;
    assert_eq!(check["findings"].as_array().unwrap().len(), 1);
    assert_eq!(check["findings"][0]["rule"], "maxFanIn");
    assert_eq!(check["findings"][0]["subject"], "src/b.py");
    assert_eq!(check["findings"][0]["actual"], 1);
}

#[when("metrics validates both configuration formats")]
fn both(world: &mut World) {
    let config = world.get::<Value>();
    world.put([validate_config(config), validate_project_config(config)].map(|r| r.map_err(|e| e.to_string())));
}

#[then("both metrics formats allow 30 incoming and 20 outgoing dependencies with no exclusions")]
fn defaults(world: &mut World) {
    for result in world.get::<Validation>() {
        let defaults = result.as_ref().unwrap();
        assert_eq!(defaults["maxFanIn"], 30);
        assert_eq!(defaults["maxFanOut"], 20);
        assert_eq!(defaults["fanExclude"], json!([]));
    }
}

struct Findings(Value);
type Validation = [Result<Value, String>; 2];

#[given(regex = r"^a metrics file with (\d+) incoming and (\d+) outgoing dependencies$")]
fn file(world: &mut World, incoming: u32, outgoing: u32) {
    world.put(report(vec![node("a.py", "file", (incoming, outgoing))]));
}

#[when(regex = r"^metrics checks dependencies with (.+)$")]
fn check(world: &mut World, settings: String) {
    let report = world.get::<Value>();
    let before = report.clone();
    let config = serde_json::from_str(&settings).unwrap();
    let check = build_check(report, &config).unwrap();
    assert_eq!(report, &before);
    world.put(Findings(check));
}
#[then(regex = r"^metrics dependency findings are (.+)$")]
fn rules(world: &mut World, expected: String) {
    let actual = world.get::<Findings>().0["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|finding| finding["rule"].as_str().unwrap())
        .collect::<Vec<_>>();
    if expected == "none" {
        assert!(actual.is_empty(), "{actual:?}");
    } else {
        assert_eq!(actual.join(","), expected);
    }
}
#[given(regex = r"^metrics file (.+) exceeds all dependency limits and has a parse error$")]
fn broken(world: &mut World, path: String) {
    let mut report = report(vec![node(&path, "file", (31, 21))]);
    report["diagnostics"] = json!([{"path":path,"message":"Parse failed"}]);
    world.put(report);
}
#[then(regex = r"^both metrics formats retain (.+) unchanged$")]
fn retained(world: &mut World, field: String) {
    for result in world.get::<Validation>() {
        assert_eq!(result.as_ref().unwrap()[&field], world.get::<Value>()[&field]);
    }
}
#[then(regex = r"^both metrics formats reject (.+)$")]
fn invalid(world: &mut World, field: String) {
    for result in world.get::<Validation>() {
        let error = result.as_ref().unwrap_err();
        assert!(error.contains(&field), "{error}");
    }
}
