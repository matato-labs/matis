use super::{
    database::{create_engine, migrate_database, run},
    migrations::REVISIONS,
};
use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, Statement};
use std::path::Path;

fn execute(db: &DatabaseConnection, sql: &str) {
    run(db.execute_unprepared(sql)).unwrap();
}
fn scalar(db: &DatabaseConnection, sql: &str) -> String {
    run(db.query_one(Statement::from_string(DbBackend::Sqlite, sql))).unwrap().unwrap().try_get("", "value").unwrap()
}
fn legacy(path: &Path, count: usize) -> DatabaseConnection {
    let db = create_engine(Some(path)).unwrap();
    execute(&db, include_str!("../../../src/matis/persistence/migrations/alembic_version.sql"));
    for &(_, sql) in &REVISIONS[..count] {
        execute(&db, sql);
    }
    execute(
        &db,
        &format!(
            "INSERT INTO alembic_version VALUES('{}'); INSERT INTO repositories VALUES('id','Coffee','/coffee',123)",
            REVISIONS[count - 1].0
        ),
    );
    let artifact = if count < 4 { ",artifact" } else { "" };
    let value = if count < 4 { ",'legacy payload'" } else { "" };
    execute(
        &db,
        &format!("INSERT INTO repository_graphs(repository_id,imported_at{artifact}) VALUES('id',456{value})"),
    );
    if count >= 2 {
        execute(&db, "UPDATE repository_graphs SET graph_revision='revision',schema_version=2,indexed_at='date',root_name='Coffee',root_path='/coffee';
            INSERT INTO graph_nodes VALUES('id','file',NULL,0,'file','file','file','coffee.py','python',NULL,'coffee.py');
            INSERT INTO graph_files VALUES('id','file',12,'hash');
            INSERT INTO graph_symbols VALUES('id','file',1,2,3,4,'signature','public');");
    }
    if count >= 3 {
        execute(
            &db,
            "INSERT INTO graph_node_metrics (repository_id,node_key,line_count,parameter_count,base_complexity,nested_complexity,loop_complexity,total_complexity,max_decision_depth)
                VALUES('id','file',1,2,3,4,5,6,7);
            INSERT INTO graph_node_decorators VALUES('id','file',0,'decorator');
            INSERT INTO graph_edges VALUES('id',0,'file','file','CALLS','SYNTACTIC','coffee.py','evidence',1,0);
            INSERT INTO graph_diagnostics VALUES('id',0,'warning','coffee.py','python','message');",
        );
    }
    if count >= 5 {
        execute(
            &db,
            "INSERT INTO graph_mutation_candidates VALUES('id','candidate','file',0,'coffee.py','python','hash','binary',NULL,'{}')",
        );
    }
    db
}
fn snapshot(db: &DatabaseConnection) -> Vec<(String, String)> {
    let tables = run(db.query_all(Statement::from_string(DbBackend::Sqlite,
        "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' AND name NOT IN ('seaql_migrations','alembic_version') ORDER BY name"))).unwrap();
    tables
        .into_iter()
        .map(|row| {
            let table: String = row.try_get("", "name").unwrap();
            let columns =
                run(db.query_all(Statement::from_string(DbBackend::Sqlite, format!("PRAGMA table_info({table})"))))
                    .unwrap()
                    .into_iter()
                    .map(|r| r.try_get::<String>("", "name").unwrap())
                    .filter(|n| !matches!(n.as_str(), "artifact" | "nested_try_catches"))
                    .collect::<Vec<_>>();
            let columns = if table == "repository_graphs" {
                [
                    "repository_id",
                    "imported_at",
                    "graph_revision",
                    "schema_version",
                    "indexed_at",
                    "root_name",
                    "root_path",
                ]
                .into_iter()
                .map(|n| if columns.iter().any(|c| c == n) { format!("\"{n}\"") } else { "NULL".into() })
                .collect::<Vec<_>>()
                .join(",")
            } else {
                columns.iter().map(|n| format!("\"{n}\"")).collect::<Vec<_>>().join(",")
            };
            let data = scalar(db, &format!("SELECT json_group_array(json_array({columns})) AS value FROM {table}"));
            (table, data)
        })
        .collect()
}

use crate::World;
use cucumber::{given, then, when};

struct Database {
    db: DatabaseConnection,
    path: std::path::PathBuf,
    _temp: tempfile::TempDir,
}

#[given("a fresh graph database")]
fn fresh(world: &mut World) {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("fresh.sqlite");
    let db = create_engine(Some(&path)).unwrap();

    world.put(Database { db, path, _temp: temp });
}

#[given(expr = "a graph database at Alembic revision {int}")]
fn from_revision(world: &mut World, count: usize) {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("legacy.sqlite");
    let db = legacy(&path, count);
    let before = snapshot(&db);

    world.put(before);
    world.put(Database { db, path, _temp: temp });
}

#[when("the graph database is upgraded")]
fn upgrade(world: &mut World) {
    migrate_database(Some(&world.get::<Database>().path)).unwrap();
}

#[then("the graph database retains every legacy row")]
fn preserved(world: &mut World) {
    let before = world.get::<Vec<(String, String)>>();
    let after = snapshot(&world.get::<Database>().db);
    assert!(before.iter().all(|row| after.contains(row)), "{before:?}");
}

#[then("graph migration history is complete")]
fn complete(world: &mut World) {
    let Database { db, .. } = world.get::<Database>();
    assert_eq!(scalar(db, "SELECT version_num AS value FROM alembic_version"), REVISIONS.last().unwrap().0);
    assert_eq!(scalar(db, "SELECT CAST(count(*) AS TEXT) AS value FROM seaql_migrations"), REVISIONS.len().to_string());
    assert_eq!(
        scalar(
            db,
            "SELECT group_concat(version,',') AS value FROM (SELECT version FROM seaql_migrations ORDER BY version)"
        ),
        REVISIONS.iter().map(|r| r.0).collect::<Vec<_>>().join(",")
    );
    assert_eq!(scalar(db, "SELECT CAST(foreign_keys AS TEXT) AS value FROM pragma_foreign_keys"), "1");
}

fn tracking(db: &DatabaseConnection) -> String {
    scalar(db, "SELECT json_group_array(json_array(version,applied_at)) AS value FROM seaql_migrations")
}

#[when("the graph database is upgraded again")]
fn repeat(world: &mut World) {
    let Database { db, path, .. } = world.get::<Database>();
    let before = (snapshot(db), tracking(db));
    migrate_database(Some(path)).unwrap();
    world.put(before);
}

#[then("graph rows and migration timestamps have not changed")]
fn unchanged(world: &mut World) {
    let db = &world.get::<Database>().db;
    assert_eq!(&(snapshot(db), tracking(db)), world.get::<(Vec<(String, String)>, String)>());
    assert_eq!(scalar(db, "SELECT CAST(count(*) AS TEXT) AS value FROM pragma_foreign_key_check"), "0");
}

#[when("graph migration starts behind a writer that releases its lock")]
fn contend(world: &mut World) {
    let Database { db, path, .. } = world.get::<Database>();
    let path = path.clone();
    execute(db, "PRAGMA journal_mode=WAL");
    let tx = run(db.get_sqlite_connection_pool().begin_with("BEGIN IMMEDIATE")).unwrap();
    let (send, receive) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || send.send(migrate_database(Some(&path))).unwrap());
    let early = receive.recv_timeout(std::time::Duration::from_millis(250));
    run(tx.commit()).unwrap();
    worker.join().unwrap();

    world.put(matches!(early, Err(std::sync::mpsc::RecvTimeoutError::Timeout)));
    receive.recv().unwrap().unwrap();
}

#[then("graph migration waits for the writer")]
fn waited(world: &mut World) {
    assert!(*world.get::<bool>());
}

#[when("a graph writer holds the lock past the migration deadline")]
fn timeout(world: &mut World) {
    let Database { db: writer, path, .. } = world.get::<Database>();
    execute(writer, "PRAGMA journal_mode=WAL");
    let db = create_engine(Some(path)).unwrap();
    execute(&db, "PRAGMA busy_timeout=10");
    let tx = run(writer.get_sqlite_connection_pool().begin_with("BEGIN IMMEDIATE")).unwrap();
    let error = run(super::migrations::migrate_with_timeout(&db, std::time::Duration::from_millis(100))).unwrap_err();
    run(tx.commit()).unwrap();

    world.get_mut::<Database>().db = db;
    world.put(error);
}

#[then("graph migration reports the timeout")]
fn timed_out(world: &mut World) {
    let error = world.get::<anyhow::Error>();
    assert!(error.to_string().contains("after 0.1 seconds"), "{error:#}");
}

fn no_adoption(db: &DatabaseConnection) {
    assert_eq!(
        scalar(db, "SELECT CAST(count(*) AS TEXT) AS value FROM sqlite_master WHERE name='seaql_migrations'"),
        "0"
    );
}

#[then("the original graph schema and rows remain intact")]
fn rolled_back(world: &mut World) {
    let db = &world.get::<Database>().db;
    assert_eq!(&snapshot(db), world.get::<Vec<(String, String)>>());
    assert_eq!(scalar(db, "SELECT version_num AS value FROM alembic_version"), "0001_initial");

    no_adoption(db);
}

#[when("graph migration retries on the same connection")]
fn retry(world: &mut World) {
    run(super::migrations::migrate(&world.get::<Database>().db)).unwrap();
}

#[given("a conflicting graph edges table")]
fn blocker(world: &mut World) {
    let db = &world.get::<Database>().db;
    execute(db, "CREATE TABLE graph_edges(blocker TEXT)");
    let before = snapshot(db);

    world.put(before);
}

#[when("the graph edges conflict is removed")]
fn remove_blocker(world: &mut World) {
    execute(&world.get::<Database>().db, "DROP TABLE graph_edges");
}

#[when("the graph database upgrade fails")]
fn rejected(world: &mut World) {
    let error = migrate_database(Some(&world.get::<Database>().path)).unwrap_err();
    world.put(error);
}

#[given(expr = "a graph database with {word} Alembic history")]
fn invalid_alembic(world: &mut World, kind: String) {
    let versions = match kind.as_str() {
        "unknown" => "('unknown')",
        "multiple" => "('0001_initial'),('0002_graph_nodes')",
        _ => panic!("invalid history {kind}"),
    };
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("bad.sqlite");
    let db = create_engine(Some(&path)).unwrap();
    execute(&db, include_str!("../../../src/matis/persistence/migrations/alembic_version.sql"));
    execute(&db, &format!("INSERT INTO alembic_version VALUES {versions}"));
    let before = scalar(&db, "SELECT group_concat(version_num) AS value FROM alembic_version");

    world.put(before);
    world.put(Database { db, path, _temp: temp });
}

#[then(expr = "graph migration reports {string} without adopting the database")]
fn invalid_history(world: &mut World, message: String) {
    let db = &world.get::<Database>().db;
    assert!(world.get::<anyhow::Error>().to_string().contains(&message));
    assert_eq!(&scalar(db, "SELECT group_concat(version_num) AS value FROM alembic_version"), world.get::<String>());
    no_adoption(db);
}

#[given(expr = "graph migration history records {string}")]
fn seaorm_version(world: &mut World, version: String) {
    let db = &world.get::<Database>().db;
    run(<super::migrations::Migrator as sea_orm_migration::MigratorTrait>::install(db)).unwrap();
    execute(db, &format!("INSERT INTO seaql_migrations VALUES('{version}',1)"));

    world.put(version);
}

#[then("the original graph migration histories remain intact")]
fn histories(world: &mut World) {
    let db = &world.get::<Database>().db;
    assert_eq!(scalar(db, "SELECT version_num AS value FROM alembic_version"), "0001_initial");

    assert_eq!(&scalar(db, "SELECT version AS value FROM seaql_migrations"), world.get::<String>());
}

#[when("graph navigation and reports read legacy metrics")]
fn metrics(world: &mut World) {
    let path = &world.get::<Database>().path;
    let mut navigation = crate::bootstrap::navigation_service(Some("id"), None, Some(path)).unwrap();
    let detail = navigation.show("file").unwrap();
    let report = crate::bootstrap::repository_service(Some(path)).unwrap().report("Coffee").unwrap();

    world.put((detail, report));
}

#[then("graph metrics omit the newer nested try count and retain legacy values")]
fn legacy_values(world: &mut World) {
    let (detail, report) = world.get::<(serde_json::Value, serde_json::Value)>();
    assert_eq!(detail["node"]["metrics"]["cyclomaticComplexity"], 6);
    assert!(detail["node"]["metrics"].get("nestedTryCatches").is_none());
    let node = report["nodes"].as_array().unwrap().iter().find(|node| node["stableKey"] == "file").unwrap();
    assert_eq!(node["metrics"]["lineCount"], 1);
}

#[then("the graph database remains at revision five")]
fn still_legacy(world: &mut World) {
    let db = &world.get::<Database>().db;
    assert_eq!(scalar(db, "SELECT version_num AS value FROM alembic_version"), "0005_mutation_candidates");
}
