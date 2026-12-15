use crate::World;
use cucumber::{given, then, when};
use matis::domain::models::Complexity;
#[path = "limits.rs"]
mod limits;
use matis::{
    domain::models::{ParsedFile, ParsedRepository, SourceFile, Symbol},
    metrics::{
        adapters::base::MetricPolicy,
        artifact::{build_artifact, build_dependency_views, validate_artifact, validate_references},
        callables::callable_metrics,
        check::{build_check, render_check},
        complexity::calculate_complexity,
        config::{default_config, load_config, load_project_config, validate_config, validate_project_config},
        cycles::circular_dependencies,
        dependency_metrics::dependency_metrics,
        report::{build_artifact_report, build_report, render_markdown},
        resolver::{Connection, ResolvedGraph},
    },
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::Path};

#[path = "help_links.rs"]
mod help_links;
#[path = "isolated.rs"]
mod isolated;

fn node(key: &str, level: &str, parent: Option<&str>) -> Value {
    json!({"stableKey": key, "type": level, "kind": level, "level": level, "parentStableKey": parent,
        "name": key, "qualifiedName": key, "path": key, "properties": {}})
}
fn edge(source: &str, target: &str, kind: &str) -> Value {
    json!({"sourceStableKey": source, "targetStableKey": target, "type": kind, "confidence": "EXTRACTED"})
}
fn file(path: &str, language: &str, source: &[u8]) -> ParsedFile {
    ParsedFile {
        source: SourceFile {
            path: path.into(),
            absolute_path: Path::new("/repo").join(path),
            language: language.into(),
            source: source.into(),
        },
        content_hash: "digest".into(),
        parse_error: None,
        symbols: vec![],
        imports: vec![],
        calls: vec![],
        inheritances: vec![],
    }
}
fn parsed_symbol(root: tree_sitter::Node<'_>, kind: &str) -> Symbol {
    Symbol {
        key: "fn".into(),
        file_path: "a.py".into(),
        language: "python".into(),
        name: "brew".into(),
        qualified_name: "a.brew".into(),
        kind: kind.into(),
        parent_key: "file:a.py".into(),
        start_byte: root.start_byte(),
        end_byte: root.end_byte(),
        start_line: root.start_position().row + 1,
        start_column: root.start_position().column + 1,
        end_line: root.end_position().row + 1,
        end_column: root.end_position().column + 1,
        signature: None,
        visibility: None,
        decorators: vec![],
        complexity: None,
        line_count: None,
        parameter_count: None,
    }
}
fn parse(language: &str, source: &[u8]) -> tree_sitter::Tree {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_language_pack::get_language(language).unwrap()).unwrap();
    parser.parse(source, None).unwrap()
}

fn config_without_limits() -> Value {
    let mut config = default_config();
    for limit in matis::metrics::config::LIMITS {
        config[limit] = Value::Null;
    }
    config
}

#[given("an empty metrics repository")]
fn empty(world: &mut World) {
    world.put((ParsedRepository::default(), Vec::<Connection>::new()));
}

#[when("metrics builds the repository artifact")]
fn artifact(world: &mut World) {
    let (repo, connections) = world.take::<(ParsedRepository, Vec<Connection>)>();
    world
        .put(build_artifact(Path::new("/repo"), &repo, ResolvedGraph { connections, external_nodes: vec![] }).unwrap());
}

#[then("the metrics artifact has only the repository and an isolated root module")]
fn root(world: &mut World) {
    let artifact = world.get::<Value>();
    assert_eq!(
        artifact["stats"],
        json!({"files": 0, "symbols": 0, "modules": 1, "types": 0,
        "callables": 0, "nodes": 2, "edges": 1, "externalNodes": 0, "parseErrors": 0})
    );
    assert_eq!(artifact["nodes"][1]["ancestorStableKeys"], json!(["repository"]));
    assert_eq!(
        artifact["nodes"][1]["properties"],
        json!({"fanIn": 0, "fanOut": 0, "transitiveChangeImpact": 0, "instability": null})
    );
    assert_eq!(artifact["circularDependencies"], json!({"version": 1, "groups": []}));
    assert!(artifact["repository"]["indexedAt"].as_str().unwrap().ends_with("+00:00"));
    validate_artifact(artifact).unwrap();
}

#[given("metrics files in z/q, a and the root with two lines each")]
fn unordered(world: &mut World) {
    let files =
        ["z/q/a.py", "a/b.py", "z/q/c.py", "root.py"].into_iter().map(|path| file(path, "python", b"a\nb")).collect();
    world.put((ParsedRepository { files }, Vec::<Connection>::new()));
}

#[then("metrics sorts modules by path and preserves file size and ancestry")]
fn order(world: &mut World) {
    let artifact = world.get::<Value>();
    let modules: Vec<_> = artifact["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|node| node["level"] == "module")
        .map(|node| node["stableKey"].clone())
        .collect();
    assert_eq!(modules, json!(["module:.", "module:a", "module:z", "module:z/q"]).as_array().unwrap().clone());
    let first_file = &artifact["nodes"][5];
    assert_eq!(first_file["properties"]["lineCount"], 2);
    assert_eq!(first_file["properties"]["bytes"], 3);
    assert_eq!(first_file["ancestorStableKeys"], json!(["repository", "module:.", "module:z", "module:z/q"]));
}

#[given("a metrics repository with a type-only import from a.py to b.py")]
fn imports(world: &mut World) {
    let repo = ParsedRepository { files: vec![file("a.py", "python", b""), file("b.py", "python", b"")] };
    let connection = Connection {
        source_key: "file:a.py".into(),
        target_key: "file:b.py".into(),
        type_: "IMPORTS".into(),
        confidence: "EXTRACTED".into(),
        path: "a.py".into(),
        line: 1,
        evidence: None,
        type_only: true,
    };
    world.put((repo, vec![connection]));
}

#[then("metrics records a file edge and full instability for a.py")]
fn enrichment(world: &mut World) {
    let artifact = world.get::<Value>();
    assert_eq!(artifact["edges"].as_array().unwrap().last().unwrap()["sourceLevel"], "file");
    assert_eq!(artifact["nodes"][2]["properties"]["instability"], json!(1.0));
}

#[then("metrics rejects a boolean fan-in and an unexpected node field after editing")]
fn edits(world: &mut World) {
    let mut artifact = world.take::<Value>();
    artifact["nodes"][0]["properties"]["fanIn"] = json!(true);
    assert!(validate_references(&artifact).unwrap_err().to_string().contains("nonnegative integer"));
    artifact["nodes"][0]["properties"].as_object_mut().unwrap().remove("fanIn");
    artifact["nodes"][0]["unexpected"] = json!(1);
    assert!(validate_artifact(&artifact).is_err());
}

#[given("metrics calls within a class and across files in one module")]
fn hierarchy(world: &mut World) {
    let nodes = vec![
        node("m", "module", None),
        node("b", "file", Some("m")),
        node("a", "file", Some("m")),
        node("class", "type", Some("a")),
        node("fn", "callable", Some("class")),
        node("fn2", "callable", Some("class")),
    ];
    let mut inferred = edge("fn", "b", "CALLS");
    inferred["confidence"] = json!("INFERRED");
    let edges = vec![
        inferred,
        edge("a", "b", "IMPORTS"),
        edge("fn", "fn2", "CALLS"),
        edge("b", "a", "REFERENCES"),
        edge("a", "b", "CONTAINS"),
    ];
    world.put((nodes, edges));
}

#[when("metrics projects dependencies by level")]
fn views(world: &mut World) {
    let (nodes, edges) = world.get::<(Vec<Value>, Vec<Value>)>();
    world.put(build_dependency_views(nodes, edges));
}

#[then("metrics keeps file order, combines edge evidence and omits module self-edges")]
fn projection(world: &mut World) {
    let views = world.get::<Value>();
    assert_eq!(views["file"]["nodes"], json!(["b", "a"]));
    assert_eq!(
        views["file"]["edges"][0],
        json!({"sourceStableKey": "a", "targetStableKey": "b", "type": "DEPENDS_ON", "level": "file", "count": 2,
        "relationshipCounts": {"CALLS": 1, "IMPORTS": 1}, "confidenceCounts": {"EXTRACTED": 1, "INFERRED": 1}})
    );
    assert_eq!(views["module"]["edges"], json!([]));
    assert_eq!(views["callable"]["edges"][0]["targetStableKey"], "fn2");
}

#[given("a metrics callable importing its own file and a file that imports back")]
fn back_edge(world: &mut World) {
    let nodes =
        vec![node("file:a", "file", None), node("file:b", "file", None), node("fn", "callable", Some("file:a"))];
    let edges =
        vec![edge("fn", "file:b", "IMPORTS"), edge("file:b", "file:a", "IMPORTS"), edge("fn", "file:a", "IMPORTS")];
    world.put((nodes, edges));
}

#[when("metrics identifies circular imports")]
fn cycles(world: &mut World) {
    let (nodes, edges) = world.get::<(Vec<Value>, Vec<Value>)>();
    world.put(circular_dependencies(nodes, edges));
}

#[then("metrics reports only the two cross-file imports in the cycle")]
fn pair(world: &mut World) {
    let result = world.get::<Value>();
    assert_eq!(result["groups"][0]["nodeStableKeys"], json!(["file:a", "file:b"]));
    assert_eq!(result["groups"][0]["exampleCycle"], json!(["file:a", "file:b", "file:a"]));
    assert_eq!(result["groups"][0]["edges"].as_array().unwrap().len(), 2);
}

#[when("the metrics return import becomes type-only")]
fn type_only(world: &mut World) {
    world.get_mut::<(Vec<Value>, Vec<Value>)>().1[1]["typeOnly"] = json!(true);
}

#[then("metrics reports no import groups")]
fn acyclic(world: &mut World) {
    assert_eq!(world.get::<Value>(), &json!({"version":1,"groups":[]}));
}

#[given("a metrics file named é🦀 importing itself")]
fn unicode(world: &mut World) {
    world.put((vec![node("file:é🦀", "file", None)], vec![edge("file:é🦀", "file:é🦀", "IMPORTS")]));
}

#[then("the metrics cycle identifier hashes ASCII-escaped JSON")]
fn digest(world: &mut World) {
    let result = world.get::<Value>();
    use sha2::{Digest, Sha256};
    let digest = format!("{:x}", Sha256::digest(br#"["file:\u00e9\ud83e\udd80"]"#));
    assert_eq!(result["groups"][0]["id"], format!("import-cycle:{digest}"));
}

#[given("a metrics Python function with two parameters, nested loops and a nested function")]
fn nested(world: &mut World) {
    let source = b"def brew(a, b):\n    for x in a:\n        while b:\n            if x:\n                pass\n    def nested():\n        if b:\n            pass\n";
    let tree = parse("python", source);
    let root = tree.root_node().named_child(0).unwrap();
    let mut file = file("a.py", "python", source);
    file.symbols.push(parsed_symbol(root, "function"));
    world.put(file);
}

#[when("metrics measures the file callables")]
fn measure(world: &mut World) {
    callable_metrics(world.get_mut::<ParsedFile>()).unwrap();
}

#[then("metrics counts eight lines, two parameters, complexity six and depth three")]
fn scores(world: &mut World) {
    let file = world.get::<ParsedFile>();
    let symbol = &file.symbols[0];
    assert_eq!(symbol.parameter_count, Some(2));
    assert_eq!(symbol.line_count, Some(8));
    let complexity = symbol.complexity.as_ref().unwrap();
    assert_eq!(complexity.base_cyclomatic_complexity, 4);
    assert_eq!(complexity.nested_cyclomatic_complexity, 1);
    assert_eq!(complexity.loop_nested_complexity, 1);
    assert_eq!(complexity.cyclomatic_complexity, 6);
    assert_eq!(complexity.max_decision_depth, 3);
}

#[given("a metrics Python function with if and two elif branches")]
fn branches(world: &mut World) {
    let source = b"def brew(a):\n    if a:\n        pass\n    elif a:\n        pass\n    elif a:\n        pass\n";
    world.put(source.to_vec());
}

#[when("metrics scores the Python decisions")]
fn decisions(world: &mut World) {
    let source = world.get::<Vec<u8>>();
    let tree = parse("python", source);
    let complexity =
        calculate_complexity(tree.root_node().named_child(0).unwrap(), &MetricPolicy::new("python"), source);
    world.put(complexity);
}

#[then("metrics counts four paths at depth one")]
fn depth(world: &mut World) {
    let complexity = world.get::<Complexity>();
    assert_eq!(complexity.base_cyclomatic_complexity, 4);
    assert_eq!(complexity.max_decision_depth, 1);
}

#[given("a metrics JavaScript function with nested try statements")]
fn exceptions(world: &mut World) {
    let source = b"function f() { try { try {} catch {} } catch {} }";
    world.put(source.to_vec());
}

#[when("metrics scores complexity without a language policy")]
fn fallback(world: &mut World) {
    let source = world.get::<Vec<u8>>();
    let tree = parse("javascript", source);
    assert!(!tree.root_node().has_error());
    world.put(matis::metrics::complexity::default_complexity(tree.root_node().named_child(0).unwrap(), source));
}

#[then("metrics omits exception nesting even after a JSON round trip")]
fn unavailable(world: &mut World) {
    let fallback = world.take::<Complexity>();
    assert_eq!(fallback.nested_try_catches, None);
    let serialized = serde_json::to_value(fallback).unwrap();
    assert!(serialized.get("nestedTryCatches").is_none());
    let restored: matis::domain::models::Complexity = serde_json::from_value(serialized).unwrap();
    assert_eq!(restored.nested_try_catches, None);
}

#[given("a metrics artifact with an empty a.py and no dependencies")]
fn empty_file(world: &mut World) {
    let mut file = node("file:a", "file", None);
    file["path"] = json!("a.py");
    file["qualifiedName"] = json!("a.py");
    file["properties"]["lineCount"] = json!(0);
    world.put(json!({"nodes":[file],"edges":[]}));
}

#[when("metrics builds the artifact report")]
fn report(world: &mut World) {
    let report = build_artifact_report(world.get::<Value>()).unwrap();
    world.put(report);
}

#[then("metrics renders zeros and unavailable instability in the complete Markdown report")]
fn markdown(world: &mut World) {
    let report = world.get::<Value>();
    assert_eq!(
        report["nodes"][0]["metrics"],
        json!({"lineCount": 0, "functionCount": 0, "measuredFunctionCount": 0, "weightedComplexitySum": 0,
        "fanIn": 0, "fanOut": 0, "transitiveChangeImpact": 0, "instability": null})
    );
    assert_eq!(
        render_markdown(report),
        concat!(
            "# Metrics\n\n- files: 1\n- modules: 0\n- types: 0\n- callables: 0\n- circularImportGroups: 0\n- parseErrors: 0\n\n",
            "## Files\n\n| Item | Location | Lines | Functions/methods | Measured functions/methods | Weighted complexity sum |\n| --- | --- | --- | --- | --- | --- |\n| `a.py` | `a.py` | 0 | 0 | 0 | 0 |\n\n",
            "## Dependencies\n\n| Item | Location | Fan-in | Fan-out | Change impact | Internal instability |\n| --- | --- | --- | --- | --- | --- |\n| `a.py` | `a.py` | 0 | 0 | 0 | N/A |\n\n",
            "Dependency metrics count distinct internal peers at each item's level, including tests and type-only dependencies. Impact excludes the item itself. Instability = fan-out / (fan-in + fan-out); isolated items are N/A."
        )
    );
}

#[given("a legacy metrics artifact with empty imports")]
fn legacy(world: &mut World) {
    world.put(json!({"nodes":[],"imports":[]}));
}

#[then("metrics treats absent edges like empty edges but rejects null, object and string edges")]
fn legacy_edges(world: &mut World) {
    let legacy = json!({"nodes":[],"imports":[]});
    let report = world.get::<Value>();
    for invalid in [Value::Null, json!({}), json!("edges")] {
        let error = build_report(&json!({"nodes": [], "edges": invalid, "imports": []})).unwrap_err();
        assert_eq!(error.to_string(), "edges must be an array");
    }
    assert_eq!(&build_report(&legacy).unwrap(), report);
    assert_eq!(&build_report(&json!({"nodes":[],"edges":[],"imports":[]})).unwrap(), report);
}

#[given("a metrics report with unavailable parameters and an isolated file")]
fn missing(world: &mut World) {
    let report = json!({"nodes": [{"subject": "a.brew", "kind": "function", "level": "callable", "path": "a.py", "line": 2, "metrics": {}},
        {"subject": "a.py", "kind": "file", "level": "file", "metrics": {"fanIn": 0, "fanOut": 0}}],
        "summary": {"circularImportGroups": 0}, "circularImports": [], "diagnostics": []});
    world.put(report);
}

#[when("metrics checks zero parameter and instability limits")]
fn zero_limits(world: &mut World) {
    let mut config = config_without_limits();
    config["maxParameters"] = json!(0);
    config["maxInstability"] = json!(0.0);
    world.put(build_check(world.get::<Value>(), &config).unwrap());
}

#[then("metrics renders only the missing parameter finding and a success message for no findings")]
fn message(world: &mut World) {
    let check = world.get::<Value>();
    assert_eq!(check["findings"].as_array().unwrap().len(), 1);
    assert_eq!(
        render_check(check),
        "## maxParameters: `a.brew`\n\nMeasured: N/A; maximum: 0.\n\n- `a.py:2`\n\n- Parameters is unavailable; cannot evaluate maximum 0.\n\nHow to fix: <https://github.com/matato-labs/matis/blob/main/docs/check-fixes.md#maxparameters>"
    );
    assert_eq!(render_check(&json!({"findings": []})), "All checks passed.");
}
