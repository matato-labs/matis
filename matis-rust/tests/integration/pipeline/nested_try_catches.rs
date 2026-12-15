use crate::support::{cli::invoke, fixtures};
use cucumber::{given, then, when};
use matis::{
    indexer::analyze_repository,
    metrics::{check::build_check, report::build_artifact_report},
};
use serde_json::{Value, json};
use std::{fs, process::Output};
use tempfile::TempDir;

const RULE: &str = "maxNestedTryCatches";
const METRIC: &str = "nestedTryCatches";

struct Analysis {
    nodes: Vec<Value>,
    violations: Vec<Value>,
}

#[given("the pipeline indexes the multilingual exception samples")]
fn index(world: &mut crate::World) {
    world.put(analyze_repository(&fixtures().join("nested_try_catches")).unwrap());
}

#[when("the pipeline checks exception complexity with default limits")]
fn analyze(world: &mut crate::World) {
    let report = build_artifact_report(world.get::<Value>()).unwrap();
    assert_eq!(report["diagnostics"], json!([]));
    let findings = build_check(&report, &json!({})).unwrap();
    let violations =
        findings["findings"].as_array().unwrap().iter().filter(|finding| finding["rule"] == RULE).cloned().collect();
    world.put(Analysis { nodes: report["nodes"].as_array().unwrap().clone(), violations });
}

fn assert_count(analysis: &Analysis, (path, name): (&str, &str), want: u64) {
    let node = analysis
        .nodes
        .iter()
        .find(|node| node["path"] == path && node["subject"].as_str().unwrap().rsplit([':', '.']).next() == Some(name))
        .unwrap_or_else(|| panic!("missing {path}::{name}"));
    let m = &node["metrics"];
    assert_eq!(m[METRIC], want, "{path}::{name}");
    let old_weight: u64 = ["cyclomaticComplexity", "nestedDecisionPenalty", "nestedLoops"]
        .into_iter()
        .map(|key| m[key].as_u64().unwrap())
        .sum();
    assert_eq!(m["weightedComplexity"], old_weight + want, "{path}::{name}");
    let finding = analysis.violations.iter().find(|finding| finding["subject"] == node["subject"]);
    assert_eq!(finding.and_then(|finding| finding["actual"].as_u64()), (want > 0).then_some(want), "{path}::{name}");
}

#[then("the pipeline adds these nested counts to complexity but counts flat and independent handlers as zero")]
fn counts(world: &mut crate::World, step: &cucumber::gherkin::Step) {
    let analysis = world.get::<Analysis>();
    for row in step.table.as_ref().unwrap().rows.iter().skip(1) {
        assert_count(analysis, (&row[0], "nested"), row[1].parse().unwrap());
        assert_count(analysis, (&row[0], "flat"), 0);
        assert_count(analysis, (&row[0], "independent"), 0);
    }
}

#[then(expr = "the pipeline counts {int} nested exceptions in Elixir function {word}")]
fn elixir(world: &mut crate::World, count: u64, name: String) {
    assert_count(world.get::<Analysis>(), ("exceptions.ex", &name), count);
}

#[then(expr = "the pipeline flags exactly {int} functions with nested exceptions")]
fn violations(world: &mut crate::World, count: usize) {
    assert_eq!(world.get::<Analysis>().violations.len(), count);
}

#[then("the pipeline omits the nesting metric for ordinary Go and Rust error handling")]
fn omitted(world: &mut crate::World) {
    let nodes = &world.get::<Analysis>().nodes;
    for path in ["errors.go", "errors.rs"] {
        let node = nodes.iter().find(|node| node["subject"] == format!("{path}::ordinary")).unwrap();
        assert!(node["metrics"].get(METRIC).is_none(), "{path}");
    }
}

#[given("the pipeline has a JSX file with one nested try statement")]
fn jsx(world: &mut crate::World) {
    let root = tempfile::tempdir().unwrap();
    fs::copy(fixtures().join("nested_try_catches/view.jsx"), root.path().join("view.jsx")).unwrap();
    world.put(root);
}

#[given("the pipeline configuration sets only the loop limit")]
fn legacy(world: &mut crate::World) {
    fs::write(world.get::<TempDir>().path().join("matis.json"), r#"{"maxNestedLoops":1}"#).unwrap();
}

#[given(expr = "the pipeline nested exception limit is {word}")]
fn limit_step(world: &mut crate::World, limit: String) {
    fs::write(world.get::<TempDir>().path().join("matis.json"), format!(r#"{{"{RULE}":{limit}}}"#)).unwrap();
}

#[when(expr = "the pipeline runs {word} on the JSX folder")]
fn markdown(world: &mut crate::World, action: String) {
    let folder = world.get::<TempDir>().path().to_str().unwrap();
    let output = invoke(&[&action, "--folder", folder]);
    world.put(output);
}

#[when("the pipeline checks the JSX folder as JSON")]
fn check_json(world: &mut crate::World) {
    let folder = world.get::<TempDir>().path().to_str().unwrap();
    let output = invoke(&["check", "--folder", folder, "--format", "json"]);
    world.put(output);
}

#[then("the pipeline reports one nested exception at view.jsx line 1 against a zero limit with rule help")]
fn finding(world: &mut crate::World) {
    let output = world.get::<Output>();
    assert_eq!(output.status.code(), Some(1));
    let findings: Value = serde_json::from_slice(&output.stdout).unwrap();
    let findings = findings["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], RULE);
    assert_eq!(findings[0]["metric"], METRIC);
    assert_eq!(findings[0]["files"], json!([{"path": "view.jsx", "line": 1}]));
    assert_eq!(findings[0]["actual"], 1);
    assert_eq!(findings[0]["limit"], 0);
    assert!(findings[0]["helpUrl"].as_str().unwrap().ends_with("#maxnestedtrycatches"));
}

#[then("the pipeline Markdown check fails with the nesting rule and source location")]
fn markdown_failure(world: &mut crate::World) {
    let output = world.get::<Output>();
    assert_eq!(output.status.code(), Some(1));
    let markdown = std::str::from_utf8(&output.stdout).unwrap();
    assert!(markdown.contains(RULE) && markdown.contains("Nested try/catch"));
    assert!(markdown.contains("view.jsx:1"));
}

#[then("the pipeline accepts the JSX folder")]
fn accepted(world: &mut crate::World) {
    assert!(world.get::<Output>().status.success());
}

#[then("the pipeline rejects the invalid nesting limit by name")]
fn invalid(world: &mut crate::World) {
    let output = world.get::<Output>();
    assert_eq!(output.status.code(), Some(1));
    assert!(std::str::from_utf8(&output.stderr).unwrap().contains(RULE));
}

#[then("the pipeline Markdown report includes the nesting column")]
fn column(world: &mut crate::World) {
    let output = world.get::<Output>();
    assert!(output.status.success());
    assert!(std::str::from_utf8(&output.stdout).unwrap().contains("| Nested try/catch |"));
}
