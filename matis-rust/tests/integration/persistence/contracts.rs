#[path = "writes.rs"]
mod writes;

use super::database::migrate_database;
use super::database::run;
use crate::{
    bootstrap::{navigation_reader, repository_service as repository_store},
    domain::navigation::ProjectSelector,
    services::repository_workflow::RepositoryWorkflow,
};
use crate::{
    domain::navigation::{NavigationReader, PathRequest, TraversalRequest},
    services::{
        navigation::NavigationService,
        navigation_source::{local_bytes, source_lines, verified_excerpt},
    },
};
use sea_orm::{ConnectionTrait, DbBackend, Statement};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

fn database() -> (tempfile::TempDir, PathBuf, RepositoryWorkflow) {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("graph%?#.sqlite");
    migrate_database(Some(&path)).unwrap();
    let store = repository_store(Some(&path)).unwrap();
    (root, path, store)
}

fn connection(path: &Path) -> sea_orm::DatabaseConnection {
    super::database::create_engine(Some(path)).unwrap()
}
fn artifact(root: &Path) -> Value {
    let bytes = b"def brew():\n    return 1\n";
    std::fs::write(root.join("coffee.py"), bytes).unwrap();
    json!({"schemaVersion": 2, "repository": {"name": "coffee", "path": root, "indexedAt": "2026-01-01T00:00:00Z"},
        "nodes": [
            {"stableKey": "file:coffee.py", "type": "file", "kind": "file", "level": "file", "name": "coffee.py", "path": "coffee.py", "properties": {"bytes": bytes.len(), "sha256": format!("{:x}", Sha256::digest(bytes)), "lineCount": 2}},
            {"stableKey": "brew", "parentStableKey": "file:coffee.py", "type": "function", "kind": "function", "level": "callable", "name": "brew", "path": "coffee.py", "startLine": 1, "endLine": 2, "properties": {"decorators": ["one", "two"], "parameterCount": 0, "cyclomaticComplexity": 1}},
            {"stableKey": "external:serve", "type": "external", "kind": "external", "level": "external", "name": "serve"}
        ], "edges": [{"sourceStableKey": "brew", "targetStableKey": "external:serve", "type": "CALLS", "confidence": "SYNTACTIC", "path": "coffee.py", "line": 1}],
        "diagnostics": [{"severity": "warning", "path": "coffee.py", "language": "python", "message": "one"}],
        "mutationCandidates": [{"id": "candidate", "path": "coffee.py", "language": "python", "sourceHash": "abc", "kind": "binary", "operator": null, "extra": [0, false]}]})
}

use super::database::absolute_path;
use crate::{
    World,
    domain::repositories::{GraphDto, RepositoryDto, RepositoryError},
    services::navigation_reader::CapabilityReader,
};
use cucumber::{given, then, when};

struct Stored {
    store: RepositoryWorkflow,
    db: PathBuf,
    temp: tempfile::TempDir,
    saved: GraphDto,
    payload: Value,
    facts: Value,
}

impl Stored {
    fn new(build: impl FnOnce(&Path) -> Value) -> Self {
        let (temp, db, mut store) = database();
        let payload = build(temp.path());
        let saved = store.save_new("Coffee", &temp.path().to_string_lossy(), &payload).unwrap();
        let facts = store.get_report_facts(&saved.repository_id).unwrap().unwrap();

        Self { store, db, temp, saved, payload, facts }
    }

    fn assert_unchanged(&mut self) {
        let Self { store, saved, facts, .. } = self;
        assert_eq!(
            serde_json::to_value(store.get_architecture(&saved.repository_id).unwrap().unwrap()).unwrap(),
            serde_json::to_value(&*saved).unwrap()
        );
        assert_eq!(store.get_report_facts(&saved.repository_id).unwrap().unwrap(), *facts);
        assert_eq!(store.list().unwrap().len(), 1);
    }
}

#[given("a stored Coffee graph")]
fn coffee(world: &mut World) {
    world.put(Stored::new(artifact));
}

#[then("stored Coffee resolves without case sensitivity and retains normalized facts")]
fn normalized(world: &mut World) {
    let Stored { store, saved, payload, .. } = world.get_mut::<Stored>();
    assert_eq!(saved.stats.files, 1);
    assert_eq!(saved.stats.symbols, 1);
    assert_eq!(saved.stats.edges, 1);
    assert_eq!(store.resolve("COFFEE").unwrap(), Some(saved.repository_id.clone()));
    assert!(store.register(&json!({"name":"coffee","location":"/different"})).is_err());
    let facts = store.get_report_facts(&saved.repository_id).unwrap().unwrap();
    assert_eq!(facts["mutationCandidates"], payload["mutationCandidates"]);
    assert_eq!(facts["nodes"][1]["parameterCount"], 0);
}

#[when("graph storage receives a replacement with an unknown parent")]
fn missing_parent(world: &mut World) {
    let Stored { store, saved, payload, .. } = world.get_mut::<Stored>();
    let mut broken = payload.clone();
    broken["nodes"][1]["parentStableKey"] = json!("missing");
    assert!(store.save(&saved.repository_id, &broken).is_err());
}

#[then("the stored Coffee graph and registration remain unchanged")]
fn unchanged(world: &mut World) {
    world.get_mut::<Stored>().assert_unchanged();
}

fn replace(world: &mut World, payload: Value) {
    let Stored { store, saved, .. } = world.get_mut::<Stored>();
    let replacement = store.save(&saved.repository_id, &payload).unwrap();
    world.put(replacement);
}

#[when("graph storage replaces Coffee with empty collections")]
fn clear(world: &mut World) {
    let empty = json!({"nodes": [], "edges": [], "diagnostics": [], "mutationCandidates": []});

    replace(world, empty);
}

#[when("graph storage replaces Coffee with an empty object")]
fn reset(world: &mut World) {
    replace(world, json!({}));
}

#[then("stored Coffee has a new revision without stale facts")]
fn empty(world: &mut World) {
    let replacement = world.get::<GraphDto>().clone();
    let Stored { store, saved, .. } = world.get_mut::<Stored>();
    assert_ne!(replacement.graph_revision, saved.graph_revision);
    assert_eq!(replacement.stats.nodes, 0);
    let facts = store.get_report_facts(&saved.repository_id).unwrap().unwrap();
    for name in ["nodes", "edges", "diagnostics", "mutationCandidates"] {
        assert_eq!(facts[name], json!([]));
    }
}

#[given("a stored Tea graph with the same stable keys")]
fn tea(world: &mut World) {
    let Stored { store, payload, .. } = world.get_mut::<Stored>();
    let second = store.save_new("Tea", "/tea", payload).unwrap();
    let before = store.get_report_facts(&second.repository_id).unwrap().unwrap();

    world.put((second, before));
}

#[then("stored Tea keeps its facts and revision")]
fn tea_intact(world: &mut World) {
    let (second, before) = world.take::<(GraphDto, Value)>();
    let store = &mut world.get_mut::<Stored>().store;
    assert_eq!(store.get_report_facts(&second.repository_id).unwrap().unwrap(), before);
    assert_eq!(store.get_architecture(&second.repository_id).unwrap().unwrap().graph_revision, second.graph_revision);
    assert_eq!(store.list().unwrap().len(), 2);
}

#[when("graph storage saves numeric metadata behind another writer")]
fn concurrent_write(world: &mut World) {
    let Stored { mut store, db: path, saved, temp, .. } = world.take::<Stored>();
    let writer = super::database::create_engine(Some(&path)).unwrap();
    let tx = run(writer.get_sqlite_connection_pool().begin_with("BEGIN IMMEDIATE")).unwrap();
    let (send, receive) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        let result = store.save(&saved.repository_id, &json!({"repository": {"name": 1.25}}));
        send.send(result).unwrap();
        store
    });
    let early = receive.recv_timeout(std::time::Duration::from_millis(250));
    run(tx.commit()).unwrap();
    let store = worker.join().unwrap();

    let waited = matches!(early, Err(std::sync::mpsc::RecvTimeoutError::Timeout));
    let replacement = receive.recv().unwrap().unwrap();

    world.put((waited, replacement, store, temp));
}

#[then("graph storage waits before committing the numeric name as text")]
fn committed(world: &mut World) {
    let (waited, replacement, mut store, _temp) =
        world.take::<(bool, GraphDto, RepositoryWorkflow, tempfile::TempDir)>();
    assert!(waited);
    assert_eq!(replacement.root_name.as_deref(), Some("1.25"));
    assert_eq!(
        store.get_architecture(&replacement.repository_id).unwrap().unwrap().graph_revision,
        replacement.graph_revision
    );
}

#[when("graph storage receives invalid record shapes for replacement and registration")]
fn invalid_shapes(world: &mut World) {
    let state = world.get_mut::<Stored>();
    for (pointer, value) in invalid_record_shapes() {
        let mut invalid = state.payload.clone();
        let Stored { store, saved, .. } = state;
        *invalid.pointer_mut(pointer).unwrap() = value;
        assert!(store.save(&saved.repository_id, &invalid).is_err(), "{pointer}: {invalid}");
        assert!(store.save_new("Invalid", "/invalid", &invalid).is_err());

        state.assert_unchanged();
    }
}
fn invalid_record_shapes() -> Vec<(&'static str, Value)> {
    let roots = [Value::Null, json!([]), json!(42), json!("not an object"), json!(true)];
    let mappings = ["/repository", "/nodes/0/properties"];
    let records = ["/nodes/0", "/edges/0", "/diagnostics/0", "/mutationCandidates/0"];
    let fields = [
        "/repository/name",
        "/repository/path",
        "/repository/indexedAt",
        "/schemaVersion",
        "/nodes/0/path",
        "/nodes/0/properties/sha256",
        "/nodes/1/properties/parameterCount",
        "/edges/0/path",
        "/diagnostics/0/message",
        "/mutationCandidates/0/operator",
    ];
    let mut invalid: Vec<_> = roots.into_iter().map(|value| ("", value)).collect();
    invalid.extend(mappings.into_iter().flat_map(|pointer| {
        [json!(true), json!(42), json!("bad"), json!([1])].into_iter().map(move |value| (pointer, value))
    }));
    invalid.extend(records.into_iter().flat_map(|pointer| {
        [Value::Null, json!(false), json!([]), json!("bad")].into_iter().map(move |value| (pointer, value))
    }));
    invalid.extend(
        fields.into_iter().flat_map(|pointer| [json!([]), json!({})].into_iter().map(move |value| (pointer, value))),
    );
    invalid
}

#[when("graph storage saves numeric and boolean metadata with a string version")]
fn metadata(world: &mut World) {
    world.put(Stored::new(|_| json!({"schemaVersion":"2","repository":{"name":42,"path":true,"indexedAt":2.5}})));
}

#[then("stored metadata uses an integer version and text fields")]
fn converted(world: &mut World) {
    let saved = &world.get::<Stored>().saved;
    assert_eq!(saved.schema_version, Some(2));
    assert_eq!(saved.root_name.as_deref(), Some("42"));
    assert_eq!(saved.root_path.as_deref(), Some("1"));
    assert_eq!(saved.indexed_at.as_deref(), Some("2.5"));
}

#[then("graph storage treats falsey repository and property mappings as empty")]
fn defaults(world: &mut World) {
    let Stored { store, temp, saved, .. } = world.get_mut::<Stored>();
    for value in [Value::Null, json!(false), json!(0), json!(""), json!([]), json!({})] {
        let mut payload = artifact(temp.path());
        payload["repository"] = value.clone();
        payload["nodes"][0]["properties"] = value;
        let saved = store.save(&saved.repository_id, &payload).unwrap();
        assert_eq!(saved.root_name, None);
    }
}

#[then("graph storage rejects fractional and nonnumeric versions without changing revision")]
fn bad_versions(world: &mut World) {
    let Stored { store, saved, .. } = world.get_mut::<Stored>();
    let before = store.get_architecture(&saved.repository_id).unwrap().unwrap().graph_revision;
    for value in [json!(1.5), json!("bad")] {
        assert!(store.save(&saved.repository_id, &json!({"schemaVersion": value})).is_err());
        assert_eq!(store.get_architecture(&saved.repository_id).unwrap().unwrap().graph_revision, before);
    }
}

#[given("a graph database path through a nested directory link")]
fn nested_link(world: &mut World) {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    std::fs::create_dir_all(root.join("actual/nested")).unwrap();
    std::os::unix::fs::symlink("actual/nested", root.join("link")).unwrap();
    std::os::unix::fs::symlink("actual/missing/child", root.join("dangling")).unwrap();
    std::os::unix::fs::symlink("loop", root.join("loop")).unwrap();

    world.put(temp);
}

#[when("graph storage creates a database one level above the link target")]
fn through_link(world: &mut World) {
    let root = world.get::<tempfile::TempDir>().path();
    let requested = root.join("link/../new.sqlite");
    assert_eq!(absolute_path(&requested).unwrap(), root.join("actual/new.sqlite"));
    migrate_database(Some(&requested)).unwrap();
}

#[then("graph storage uses the target parent even for a dangling link")]
fn resolved(world: &mut World) {
    let root = world.get::<tempfile::TempDir>().path();
    assert!(root.join("actual/new.sqlite").exists());
    assert!(!root.join("new.sqlite").exists());
    assert_eq!(absolute_path(&root.join("dangling/../new.sqlite")).unwrap(), root.join("actual/missing/new.sqlite"));
}

#[then("graph storage refuses a link cycle")]
fn cycles(world: &mut World) {
    let root = world.get::<tempfile::TempDir>().path();
    assert!(absolute_path(&root.join("loop/file")).is_err());
    assert_eq!(local_bytes(root.join("loop").to_str().unwrap(), "file").0, "unsafe");
}

type EmptyStore = (tempfile::TempDir, PathBuf, RepositoryWorkflow);

#[given("an empty graph store")]
fn empty_store(world: &mut World) {
    world.put(database());
}

#[when("graph storage receives malformed collections, cyclic parents and dangling edges")]
fn malformed(world: &mut World) {
    let (temp, _, store) = world.get_mut::<EmptyStore>();
    let payload = artifact(temp.path());
    for field in ["nodes", "edges", "diagnostics", "mutationCandidates"] {
        let mut broken = payload.clone();
        broken[field] = json!({});
        assert!(store.save_new("invalid", "/tmp", &broken).is_err());
        assert!(store.list().unwrap().is_empty());
    }
    let mut broken = payload.clone();
    broken["nodes"][0]["parentStableKey"] = json!("brew");
    assert!(store.save_new("invalid", "/tmp", &broken).unwrap_err().to_string().contains("cyclic parentage"));
    broken = payload.clone();
    broken["edges"][0]["targetStableKey"] = json!("missing");
    assert!(store.save_new("invalid", "/tmp", &broken).is_err());
}

#[then("the graph store has no registrations")]
fn no_registration(world: &mut World) {
    let (_, _, store) = world.get_mut::<EmptyStore>();
    assert!(store.list().unwrap().is_empty());
}

#[when("stored graph navigation opens Coffee at its saved revision")]
fn navigate(world: &mut World) {
    let Stored { db, saved, .. } = world.get::<Stored>();
    let reader = navigation_reader(ProjectSelector::Name("COFFEE"), Some(&saved.graph_revision), Some(db)).unwrap();

    world.put(NavigationService::new(reader));
}

#[then("stored graph navigation finds brew and its external call in order")]
fn call(world: &mut World) {
    let service = world.get_mut::<NavigationService>();
    assert_eq!(service.find("coffee.py", 10).unwrap()["nodes"][0]["level"], "file");
    assert_eq!(service.children("file:coffee.py", 1, 0.into()).unwrap()["nextOffset"], Value::Null);
    let shown = service.show("brew").unwrap();
    assert_eq!(shown["node"]["decorators"], json!(["one", "two"]));
    assert_eq!(shown["ancestors"][0]["stableKey"], "file:coffee.py");
    let request = TraversalRequest {
        key: "brew".into(),
        direction: "out".into(),
        relations: vec!["CALLS".into()],
        depth: 2,
        max_nodes: 30,
        max_edges: 100,
    };
    let context = service.context(&request).unwrap();
    assert_eq!(context["truncated"], false);
    assert_eq!(context["boundaries"][0]["expandable"], false);
    let path = service.path(&PathRequest { target: "external:serve".into(), traversal: request }).unwrap();
    assert_eq!(path["status"], "found");
    assert_eq!(path["path"], json!(["brew", "external:serve"]));
    assert_eq!(service.source("brew", 1, None).unwrap()["source"]["nextStartLine"], 2);
}

#[when("the stored Coffee source changes")]
fn edit_source(world: &mut World) {
    let temp = &world.get::<Stored>().temp;
    std::fs::write(temp.path().join("coffee.py"), "changed").unwrap();
}

#[then("stored graph navigation detects changed source, stale revisions and missing nodes")]
fn stale(world: &mut World) {
    let db = world.get::<Stored>().db.clone();
    let service = world.get_mut::<NavigationService>();
    assert_eq!(service.source("brew", 80, None).unwrap()["source"]["status"], "changed");
    assert!(
        navigation_reader(ProjectSelector::Name("Coffee"), Some("stale"), Some(&db))
            .err()
            .unwrap()
            .to_string()
            .contains("Stale graph revision")
    );
    assert!(service.show("missing").unwrap_err().to_string().starts_with("Node not found: missing"));
}

#[when("stored graph navigation requests a 500 digit start line")]
fn huge_line(world: &mut World) {
    let db = &world.get::<Stored>().db;
    let reader = navigation_reader(ProjectSelector::Name("Coffee"), None, Some(db)).unwrap();
    let mut service = NavigationService::new(reader);
    let decimal = "1234567890".repeat(50);
    let huge: serde_json::Number = decimal.parse().unwrap();
    let result = service.source("brew", 80, Some(huge.clone())).unwrap();

    world.put((decimal, huge, result));
    world.put(service);
}

#[then("the stored source response preserves the exact line and returns no text")]
fn exact_line(world: &mut World) {
    let (decimal, huge, result) = world.get::<(String, serde_json::Number, Value)>();
    assert_eq!(result["filters"]["startLine"], json!(huge));
    assert_eq!(result["source"]["startLine"], json!(huge));
    assert_eq!(result["source"]["endLine"], 2);
    assert_eq!(result["source"]["lines"], json!([]));
    assert_eq!(result["source"]["nextStartLine"], Value::Null);
    assert_eq!(result["source"]["truncated"], false);
    assert!(crate::cli::graph_source_output::source_text(result).contains(&format!("\"startLine\": {decimal}")));
}

#[then("stored graph navigation rejects overflowing offsets without changing revision")]
fn large_offsets(world: &mut World) {
    let (_, huge, _) = world.take::<(String, serde_json::Number, Value)>();
    let service = world.get_mut::<NavigationService>();
    assert!(
        service
            .children("file:coffee.py", 30, huge)
            .unwrap_err()
            .to_string()
            .contains("too large to convert to SQLite INTEGER")
    );
    let huge = (i64::MAX as u64 + 1).into();
    assert!(service.children("file:coffee.py", 30, huge).is_err());

    let Stored { store, saved, .. } = world.get_mut::<Stored>();
    assert_eq!(store.get_architecture(&saved.repository_id).unwrap().unwrap().graph_revision, saved.graph_revision);
}

#[when("stored graph navigation opens absent and empty databases")]
fn uninitialized(world: &mut World) {
    let temp = tempfile::tempdir().unwrap();
    let db = temp.path().join("absent/db.sqlite");
    assert!(navigation_reader(ProjectSelector::Name("no"), None, Some(&db)).is_err());
    let db = temp.path().join("empty.sqlite");
    std::fs::write(&db, []).unwrap();

    let error = navigation_reader(ProjectSelector::Name("no"), None, Some(&db)).err().unwrap().to_string();
    world.put((temp, error));
}

#[then("stored graph navigation leaves them uninitialized")]
fn no_creation(world: &mut World) {
    let (temp, error) = world.get::<(tempfile::TempDir, String)>();
    let db = temp.path().join("absent/db.sqlite");
    assert!(!db.exists());
    assert!(!db.parent().unwrap().exists());

    assert!(error.contains("Missing graph schema/index"));
    assert_eq!(std::fs::metadata(temp.path().join("empty.sqlite")).unwrap().len(), 0);
}

#[given("a pinned Coffee reader")]
fn pin(world: &mut World) {
    let db = &world.get::<Stored>().db;
    let reader = navigation_reader(ProjectSelector::Name("Coffee"), None, Some(db)).unwrap();

    world.put(reader);
}

#[then("the pinned Coffee reader still sees the original graph")]
fn pinned(world: &mut World) {
    let saved = world.get::<Stored>().saved.clone();
    let reader = world.get_mut::<CapabilityReader>();
    let detail = reader.node("brew").unwrap();
    assert_eq!(detail["name"], "brew");
    assert_eq!(detail["startLine"], 1);
    assert_eq!(detail["metrics"]["parameterCount"], 0);
    assert_eq!(detail["decorators"], json!(["one", "two"]));
    assert_eq!(reader.file("coffee.py").unwrap().len(), 1);
    assert_eq!(reader.diagnostics(&["coffee.py".into()], 31).unwrap()[0]["message"], "one");
    assert_eq!(reader.overview().unwrap()["relations"], json!([{"type":"CALLS","count":1}]));
    assert_eq!(reader.snapshot().revision, saved.graph_revision);
}

#[then("a new Coffee reader sees only the replacement")]
fn latest(world: &mut World) {
    let db = &world.get::<Stored>().db;
    let replacement = world.get::<GraphDto>();
    let mut current = navigation_reader(ProjectSelector::Name("Coffee"), None, Some(db)).unwrap();
    assert_eq!(current.snapshot().revision, replacement.graph_revision);
    assert!(current.node("brew").is_err());
}

#[then("the stored graph read session cannot delete repositories")]
fn read_only(world: &mut World) {
    let Stored { store, saved, db, .. } = world.get_mut::<Stored>();
    let readonly = super::navigation_database::readonly_session(Some(db)).unwrap();
    assert!(run(readonly.execute_unprepared("DELETE FROM repositories")).is_err());
    assert!(store.exists(&saved.repository_id).unwrap());
}

#[when("graph storage registers repositories at the same time with special characters")]
fn register(world: &mut World) {
    let (temp, db, store) = world.get_mut::<EmptyStore>();
    let first = store.register(&json!({"name":"Coffee'_%","location":"/one"})).unwrap();
    let second = store.register(&json!({"name":"Tea","location":"/two"})).unwrap();
    run(connection(db).execute_unprepared("UPDATE repositories SET created_at=1")).unwrap();
    let mut reader_payload = artifact(temp.path());
    reader_payload["nodes"][1]["name"] = json!("brew'_%");
    store.save(&first.id, &reader_payload).unwrap();

    world.put((first, second));
}

#[then("stored repositories sort by ID and names match literally without case sensitivity")]
fn literal_names(world: &mut World) {
    let (first, second) = world.take::<(RepositoryDto, RepositoryDto)>();
    let (_, _, store) = world.get_mut::<EmptyStore>();
    let mut expected = vec![first.id.clone(), second.id];
    expected.sort();
    assert_eq!(store.list().unwrap().into_iter().map(|r| r.id).collect::<Vec<_>>(), expected);
    assert_eq!(store.resolve("COFFEE'_%").unwrap(), Some(first.id.clone()));
    assert_eq!(store.resolve("' OR 1=1 --").unwrap(), None);
    assert!(!store.exists("missing").unwrap());
}

#[then("stored node search treats special characters literally")]
fn literal_symbols(world: &mut World) {
    let (_, db, _) = world.get::<EmptyStore>();
    let mut reader = navigation_reader(ProjectSelector::Name("Coffee'_%"), None, Some(db)).unwrap();
    assert_eq!(reader.find("'_%", 10).unwrap().len(), 1);
    assert!(reader.find("' OR 1=1 --", 10).unwrap().is_empty());
}

#[given("a legacy graph artifact without a revision")]
fn legacy(world: &mut World) {
    let temp = tempfile::tempdir().unwrap();
    let db = temp.path().join("db.sqlite");
    let connection = super::database::create_engine(Some(&db)).unwrap();
    run(connection
        .execute_unprepared(include_str!("../../../src/matis/persistence/migrations/versions/0001_initial.sql")))
    .unwrap();
    run(connection.execute_unprepared("CREATE TABLE alembic_version(version_num VARCHAR(32) NOT NULL PRIMARY KEY); INSERT INTO alembic_version VALUES('0001_initial'); INSERT INTO repositories VALUES('id','old','/old',1); INSERT INTO repository_graphs VALUES('id','{}',2);")).unwrap();
    drop(connection);

    world.put((temp, db));
}

#[when("graph storage upgrades the legacy artifact")]
fn upgrade(world: &mut World) {
    let (_, db) = world.get::<(tempfile::TempDir, PathBuf)>();
    migrate_database(Some(db)).unwrap();
}

#[then("the stored legacy project has no indexed graph or import date")]
fn no_backfill(world: &mut World) {
    let (_, db) = world.get::<(tempfile::TempDir, PathBuf)>();
    let mut store = repository_store(Some(db)).unwrap();
    assert!(store.get_architecture("id").unwrap().is_none());
    assert_eq!(store.list().unwrap()[0].imported_at, None);
}

#[when("graph storage initializes a new schema")]
fn schema(world: &mut World) {
    let (_temp, db, _store) = database();
    let connection = super::database::create_engine(Some(&db)).unwrap();
    let rows = run(connection.query_all(Statement::from_string(
        DbBackend::Sqlite,
        "SELECT name, sql FROM sqlite_master WHERE sql IS NOT NULL AND name != 'seaql_migrations' ORDER BY name",
    )))
    .unwrap();
    let actual = json!(
        rows.into_iter()
            .map(|r| vec![r.try_get::<String>("", "name").unwrap(), r.try_get::<String>("", "sql").unwrap()])
            .collect::<Vec<_>>()
    );

    world.put(actual);
}

#[then("the stored schema matches the Python table and index definitions")]
fn parity(world: &mut World) {
    let actual = world.take::<Value>();
    let expected: Value =
        serde_json::from_str(include_str!("../../../src/matis/persistence/migrations/schema.json")).unwrap();
    assert_eq!(actual, expected);
}

#[given("a stored registration without a graph")]
fn unindexed(world: &mut World) -> anyhow::Result<()> {
    let store = &mut world.get_mut::<Stored>().store;
    let unindexed = store.register(&json!({"name":"Unindexed","location":"/unindexed"}))?;
    assert_eq!(store.get_report_facts(&unindexed.id)?, None);

    Ok(())
}

#[then("stored Coffee candidates match the artifact")]
fn candidates(world: &mut World) -> anyhow::Result<()> {
    let Stored { store, temp, payload: graph, .. } = world.get_mut::<Stored>();
    assert_eq!(json!(store.saved_folder_candidates(temp.path())?), graph["mutationCandidates"]);

    Ok(())
}

fn execute(world: &World, sql: &str) {
    run(connection(&world.get::<Stored>().db).execute_unprepared(sql)).unwrap();
}

#[when("the stored graph metrics table is removed")]
fn remove_metrics(world: &mut World) {
    execute(world, "DROP TABLE graph_node_metrics");
}

#[then("stored Coffee reports fail")]
fn broken_report(world: &mut World) {
    let Stored { store, saved, .. } = world.get_mut::<Stored>();
    assert!(store.get_report_facts(&saved.repository_id).is_err());
}

#[when("the stored candidate payload becomes invalid JSON")]
fn corrupt(world: &mut World) {
    execute(world, "UPDATE graph_mutation_candidates SET payload = 'invalid JSON'");
}

#[then("the stored candidate read reports a server error")]
fn server_error(world: &mut World) {
    let Stored { store, temp, .. } = world.get_mut::<Stored>();
    let error = store.saved_folder_candidates(temp.path()).unwrap_err();
    assert_eq!(error.downcast_ref::<RepositoryError>().unwrap().status, 500);
}

#[when("the stored graph loses its revision")]
fn remove_revision(world: &mut World) {
    execute(world, "UPDATE repository_graphs SET graph_revision = NULL");
}

#[then("stored candidate reads require reindexing even after reopening")]
fn missing_revision(world: &mut World) -> anyhow::Result<()> {
    let Stored { store, saved, temp, db, .. } = world.get_mut::<Stored>();
    let id = &saved.repository_id;
    assert_eq!(
        store.saved_folder_candidates(temp.path()).unwrap_err().downcast_ref::<RepositoryError>().unwrap().status,
        409
    );
    assert_eq!(store.get_report_facts(id)?, None);
    let mut service = repository_store(Some(db))?;
    assert_eq!(
        service.saved_folder_candidates(temp.path()).unwrap_err().downcast_ref::<RepositoryError>().unwrap().status,
        409
    );
    Ok(())
}

#[given("a stored source folder with mixed line endings and escaping links")]
fn folder(world: &mut World) {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("root");
    std::fs::create_dir(&root).unwrap();
    std::fs::write(root.join("good"), "a\r\nb\n").unwrap();
    std::os::unix::fs::symlink(temp.path(), root.join("escape")).unwrap();
    std::os::unix::fs::symlink(temp.path().join("missing"), root.join("missing_escape")).unwrap();

    world.put(temp);
}

#[when("stored source access requests only the second line")]
fn excerpt(world: &mut World) {
    let node = json!({"path": "good", "level": "file"});
    let options = crate::domain::navigation::SourceOptions { max_lines: 1, start_line: Some(2.into()) };

    world.put((verified_excerpt(&node, b"a\r\nb\n", &options), verified_excerpt(&node, &[255], &options)));
}

#[then("stored source access respects line endings and rejects unsupported encoding")]
fn lines(world: &mut World) {
    let (valid, invalid) = world.get::<(Value, Value)>();
    assert_eq!(source_lines(b"a\rb\r\nc\n").unwrap(), vec!["a\rb", "c"]);
    assert!(source_lines(&[255]).is_err());

    assert_eq!(valid["lines"], json!(["b"]));
    assert_eq!(invalid["status"], "unsupported_encoding");
}

#[then("stored source access rejects parent traversal and both live and dangling escapes")]
fn unsafe_paths(world: &mut World) {
    let root = world.get::<tempfile::TempDir>().path().join("root");
    assert_eq!(local_bytes(root.to_str().unwrap(), "../outside").0, "unsafe");
    assert_eq!(local_bytes(root.to_str().unwrap(), "escape").0, "unsafe");
    assert_eq!(local_bytes(root.to_str().unwrap(), "missing_escape").0, "unsafe");
}
