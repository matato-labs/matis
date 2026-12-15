use super::{NavigationReader, ProjectSelector, Stored, connection, navigation_reader, run};
use crate::domain::repositories::{GraphDto, RepositoryError};
use sea_orm::{ConnectionTrait, DbBackend, Statement};
use serde_json::{Value, json};

fn repeated_artifact(count: usize) -> Value {
    let mut nodes = vec![json!({"stableKey": "file", "type": "file", "kind": "file", "level": "file",
        "name": "sample.py", "path": "sample.py", "properties": {"bytes": 123, "sha256": "abc"}})];
    nodes.extend((0..count).map(|i| {
        json!({"stableKey": format!("symbol:{i}"), "parentStableKey": "file",
        "type": "function", "kind": "function", "level": "callable", "name": format!("f{i}"),
        "path": "sample.py", "startLine": i + 1, "endLine": i + 2,
        "properties": {"decorators": ["one", "two"], "lineCount": 2, "parameterCount": 0,
            "cyclomaticComplexity": 1}})
    }));
    json!({"nodes": nodes,
        "edges": (0..count).map(|i| json!({"sourceStableKey": format!("symbol:{i}"),
            "targetStableKey": "file", "type": "CALLS", "confidence": "SYNTACTIC"})).collect::<Vec<_>>(),
        "diagnostics": (0..count).map(|i| json!({"severity": "warning", "path": "sample.py",
            "language": "python", "message": format!("warning {i}")})).collect::<Vec<_>>(),
        "mutationCandidates": (0..count).map(|i| json!({"id": format!("candidate:{i}"),
            "path": "sample.py", "language": "python", "sourceHash": "abc", "kind": "binary",
            "operator": null, "extra": [i, false]})).collect::<Vec<_>>()})
}

fn add_symbol_details(i: usize, node: &mut Value) {
    node["kind"] = json!("method");
    node["language"] = json!("python");
    node["qualifiedName"] = json!(format!("sample.f{i}"));
    node["startColumn"] = json!(i + 3);
    node["endColumn"] = json!(i + 4);
    node["signature"] = if i.is_multiple_of(2) { json!(format!("f{i}()")) } else { Value::Null };
    node["properties"]["visibility"] = json!("public");
    for (offset, &name) in crate::domain::graph_artifact::METRIC_NAMES.iter().enumerate() {
        node["properties"][name] = json!(i + offset);
    }
}

fn detailed_artifact() -> Value {
    let mut payload = repeated_artifact(200);
    for (i, node) in payload["nodes"].as_array_mut().unwrap().iter_mut().enumerate().skip(1) {
        add_symbol_details(i, node);
    }
    payload["nodes"].as_array_mut().unwrap().extend((1..200).map(|i| {
        json!({
            "stableKey": format!("file:{i}"), "type": "file", "kind": "file", "level": "file",
            "name": format!("extra{i}.py"), "path": format!("extra{i}.py"),
            "properties": {"bytes": i, "sha256": format!("hash:{i}")}
        })
    }));
    for (i, edge) in payload["edges"].as_array_mut().unwrap().iter_mut().enumerate() {
        edge["path"] = json!("sample.py");
        edge["evidence"] = if i.is_multiple_of(2) { json!("call") } else { Value::Null };
        edge["line"] = json!(i + 1);
        edge["typeOnly"] = json!(i.is_multiple_of(2));
    }
    payload
}

fn assert_symbol(detail: &Value, expected: &Value) {
    for field in [
        "stableKey",
        "parentStableKey",
        "type",
        "kind",
        "level",
        "name",
        "language",
        "qualifiedName",
        "path",
        "startLine",
        "startColumn",
        "endLine",
        "endColumn",
        "signature",
    ] {
        assert_eq!(detail[field], expected[field], "{field}");
    }
    for field in ["decorators", "visibility"] {
        assert_eq!(detail[field], expected["properties"][field], "{field}");
    }
    for field in crate::domain::graph_artifact::METRIC_NAMES {
        assert_eq!(detail["metrics"][field], expected["properties"][field], "{field}");
    }
}

use crate::World;
use cucumber::{given, then, when};

#[given("a storage artifact with 200 files and 200 detailed symbols")]
fn detailed(world: &mut World) {
    world.put(detailed_artifact());
}

#[given(expr = "a storage artifact with {int} symbols")]
fn symbols(world: &mut World, count: usize) {
    world.put(repeated_artifact(count));
}

#[given("the storage artifact lists the file last")]
fn children_first(world: &mut World) {
    let payload = world.get_mut::<Value>();
    payload["nodes"].as_array_mut().unwrap().rotate_left(1);
}

#[given("a storage artifact with Rust and Python mutation candidates")]
fn candidates(world: &mut World) {
    let mut payload = repeated_artifact(0);
    payload["nodes"].as_array_mut().unwrap().push(json!({
        "stableKey": "other-file", "type": "file", "kind": "file", "level": "file",
        "name": "other.rs", "path": "other.rs", "properties": {}
    }));
    payload["mutationCandidates"] = json!([
        {"id": "candidate:z", "path": "other.rs", "language": "rust", "sourceHash": "rust-hash",
         "kind": "unary", "operator": "!", "extra": [1, true]},
        {"id": "candidate:a", "path": "sample.py", "language": "python", "sourceHash": "python-hash",
         "kind": "binary", "operator": null, "extra": [0, false]}
    ]);

    world.put(payload);
}

#[when("graph storage saves the artifact")]
fn store_artifact(world: &mut World) {
    let payload = world.take::<Value>();
    world.put(Stored::new(|_| payload));
}

#[when("graph storage saves the same artifact again")]
fn replace(world: &mut World) {
    let Stored { store, saved, payload, .. } = world.get_mut::<Stored>();
    let replacement = store.save(&saved.repository_id, payload).unwrap();
    world.put(replacement);
}

#[then("graph storage retains ordered details including nulls")]
fn details(world: &mut World) {
    let Stored { store, db, payload, saved, .. } = world.get_mut::<Stored>();
    assert_eq!(saved.stats.nodes, 400);
    assert_eq!(saved.stats.files, 200);
    assert_eq!(saved.stats.symbols, 200);
    assert_eq!(saved.stats.edges, 200);
    assert_table_counts(db);
    let facts = store.get_report_facts(&saved.repository_id).unwrap().unwrap();
    assert_eq!(facts["mutationCandidates"], payload["mutationCandidates"]);
    assert_eq!(facts["diagnostics"], payload["diagnostics"]);
    assert_eq!(facts["edges"], payload["edges"]);
    let mut reader = navigation_reader(ProjectSelector::Name("Coffee"), None, Some(db)).unwrap();
    assert_eq!(reader.node("file").unwrap()["file"], json!({"bytes": 123, "sha256": "abc"}));
    for i in 0..200 {
        let expected = &payload["nodes"][i + 1];
        assert_eq!(facts["nodes"][i + 1]["stableKey"], expected["stableKey"]);
        let detail = reader.node(&format!("symbol:{i}")).unwrap();
        assert_symbol(&detail, expected);
    }
    for i in 1..200 {
        assert_eq!(
            reader.node(&format!("file:{i}")).unwrap()["file"],
            json!({"bytes": i, "sha256": format!("hash:{i}")})
        );
    }
}

#[then("graph storage changes only the revision without duplicating rows")]
fn only_revision(world: &mut World) {
    let replacement = world.take::<GraphDto>();
    let Stored { store, db, saved, facts, .. } = world.get_mut::<Stored>();
    assert_table_counts(db);
    assert_ne!(replacement.graph_revision, saved.graph_revision);
    let mut expected = facts.clone();
    expected["graphRevision"] = json!(replacement.graph_revision);
    assert_eq!(store.get_report_facts(&saved.repository_id).unwrap().unwrap(), expected);
}

fn assert_table_counts(db: &std::path::Path) {
    for (table, expected) in [
        ("graph_nodes", 400),
        ("graph_files", 200),
        ("graph_symbols", 200),
        ("graph_node_metrics", 200),
        ("graph_node_decorators", 400),
        ("graph_mutation_candidates", 200),
        ("graph_edges", 200),
        ("graph_diagnostics", 200),
    ] {
        let row = run(connection(db)
            .query_one(Statement::from_string(DbBackend::Sqlite, format!("SELECT COUNT(*) AS count FROM {table}"))))
        .unwrap()
        .unwrap();
        assert_eq!(row.try_get::<i64>("", "count").unwrap(), expected, "{table}");
    }
}

#[then("graph storage returns all 1001 symbols and the first 31 diagnostics in order")]
fn batched(world: &mut World) {
    let Stored { store, db, saved, payload, .. } = world.get_mut::<Stored>();
    let facts = store.get_report_facts(&saved.repository_id).unwrap().unwrap();
    assert_eq!(facts["nodes"].as_array().unwrap().len(), 1002);
    assert_eq!(facts["nodes"][1001]["stableKey"], "symbol:1000");
    assert_eq!(facts["nodes"][1001]["parameterCount"], 0);
    let mut reader = navigation_reader(ProjectSelector::Name("Coffee"), None, Some(db)).unwrap();
    let children = reader.children("file", 1001, 0).unwrap();
    assert_eq!(children.len(), 1001);
    assert_eq!(children[1000]["stableKey"], "symbol:1000");
    assert_eq!(children[1000]["startLine"], 1001);
    let mut paths = vec!["missing".to_owned(); 1001];
    paths[0] = "sample.py".into();
    paths[1000] = "sample.py".into();
    assert_eq!(reader.diagnostics(&paths, 31).unwrap(), payload["diagnostics"].as_array().unwrap()[..31]);
}

#[then("graph storage retains the parent link and the original node order")]
fn ordinals(world: &mut World) {
    let Stored { store, db, saved, payload, .. } = world.get_mut::<Stored>();
    let facts = store.get_report_facts(&saved.repository_id).unwrap().unwrap();
    let keys =
        |value: &Value| value["nodes"].as_array().unwrap().iter().map(|n| n["stableKey"].clone()).collect::<Vec<_>>();
    assert_eq!(keys(&facts), keys(payload));
    let rows = run(connection(db).query_all(Statement::from_string(
        DbBackend::Sqlite,
        "SELECT node_key, parent_key, ordinal FROM graph_nodes ORDER BY ordinal",
    )))
    .unwrap();
    assert_eq!(rows.len(), 201);
    assert_eq!(rows[0].try_get::<String>("", "parent_key").unwrap(), "file");
    assert_eq!(rows[200].try_get::<String>("", "node_key").unwrap(), "file");
    assert_eq!(rows[200].try_get::<i64>("", "ordinal").unwrap(), 200);
}

#[then("graph storage keeps candidate columns and payloads linked to their files")]
fn candidate_rows(world: &mut World) {
    let Stored { db, saved, payload, .. } = world.get::<Stored>();
    let rows = run(connection(db).query_all(Statement::from_string(
        DbBackend::Sqlite,
        "SELECT repository_id, candidate_id, file_key, ordinal, path, language, source_hash, \
         kind, operator, payload FROM graph_mutation_candidates ORDER BY ordinal",
    )))
    .unwrap();
    assert_eq!(rows.len(), 2);
    for (ordinal, (row, file_key)) in rows.iter().zip(["other-file", "file"]).enumerate() {
        let expected = &payload["mutationCandidates"][ordinal];
        assert_eq!(row.try_get::<String>("", "repository_id").unwrap(), saved.repository_id);
        assert_eq!(row.try_get::<String>("", "file_key").unwrap(), file_key);
        assert_eq!(row.try_get::<i64>("", "ordinal").unwrap(), ordinal as i64);
        assert_candidate_strings(row, expected);
        assert_eq!(row.try_get::<Option<String>>("", "operator").unwrap().as_deref(), expected["operator"].as_str());
        let stored_payload: String = row.try_get("", "payload").unwrap();
        assert_eq!(serde_json::from_str::<Value>(&stored_payload).unwrap(), *expected);
    }
}

fn assert_candidate_strings(row: &sea_orm::QueryResult, expected: &Value) {
    for (column, field) in [
        ("candidate_id", "id"),
        ("path", "path"),
        ("language", "language"),
        ("source_hash", "sourceHash"),
        ("kind", "kind"),
    ] {
        assert_eq!(row.try_get::<String>("", column).unwrap(), expected[field].as_str().unwrap(), "{column}");
    }
}

#[given("graph storage can reject or ignore diagnostics")]
fn triggers(world: &mut World) {
    let db = &world.get::<Stored>().db;
    run(connection(db).execute_unprepared(
        "CREATE TRIGGER reject_diagnostic BEFORE INSERT ON graph_diagnostics \
         WHEN NEW.message = 'rejected' BEGIN SELECT RAISE(ABORT, 'diagnostic rejected'); END; \
         CREATE TRIGGER ignore_diagnostic BEFORE INSERT ON graph_diagnostics \
         WHEN NEW.message = 'ignored' BEGIN SELECT RAISE(IGNORE); END;",
    ))
    .unwrap();
}

#[given(expr = "the storage artifact sets {word} to {word}")]
fn change_field(world: &mut World, field: String, value: String) {
    let payload = world.get_mut::<Value>();
    let value = serde_json::from_str::<Value>(&value).unwrap_or(Value::String(value));
    if field == "/diagnostics/180../message" {
        for diagnostic in &mut payload["diagnostics"].as_array_mut().unwrap()[180..] {
            diagnostic["message"] = value.clone();
        }
    } else {
        *payload.pointer_mut(&field).unwrap() = value;
    }
}

#[when("graph storage attempts both replacement and registration")]
fn attempt(world: &mut World) {
    let payload = world.take::<Value>();
    let Stored { store, saved, .. } = world.get_mut::<Stored>();
    let results = [store.save(&saved.repository_id, &payload), store.save_new("Rejected", "/rejected", &payload)];
    world.put(results);
}

#[then(expr = "both graph writes report status 500 with {string}")]
fn failures(world: &mut World, message: String) {
    for result in world.take::<[anyhow::Result<GraphDto>; 2]>() {
        assert_write_error(result, &message);
    }
}

fn assert_write_error(result: anyhow::Result<GraphDto>, message: &str) {
    let error = result.unwrap_err();
    assert!(error.to_string().contains(message), "{error}");
    assert_eq!(error.downcast_ref::<RepositoryError>().unwrap().status, 500);
}

#[when(expr = "graph storage times {int} replacements")]
fn timing(world: &mut World, count: usize) {
    let Stored { store, saved, payload, .. } = world.get_mut::<Stored>();
    let mut results = Vec::new();
    for _ in 0..count {
        let start = std::time::Instant::now();
        let result = store.save(&saved.repository_id, payload).unwrap();
        eprintln!("save 2001 nodes / 16002 graph rows: {:?}", start.elapsed());

        results.push(result);
    }
    world.put(results);
}

#[then("each timed graph write stores 2001 nodes and 2000 edges")]
fn timed_rows(world: &mut World) {
    for result in world.get::<Vec<GraphDto>>() {
        assert_eq!(result.stats.nodes, 2001);
        assert_eq!(result.stats.edges, 2000);
    }
}
