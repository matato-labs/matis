//! Failed discovery must not replace a previously saved graph.
#![cfg(unix)]
use matis::{
    bootstrap::{migrate_database, repository_service},
    indexer::analyze_repository,
};
use std::{fs, os::unix::fs::PermissionsExt};

use cucumber::{given, then, when};
struct Saved {
    workspace: tempfile::TempDir,
    name: String,
    id: String,
    revision: String,
    facts: Option<serde_json::Value>,
}

#[given("source discovery has saved a Python repository graph")]
fn save(world: &mut crate::World) -> anyhow::Result<()> {
    let workspace = tempfile::tempdir()?;
    let root = workspace.path().join("repo");
    let src = root.join("src");
    fs::create_dir_all(&src)?;
    fs::write(src.join("main.py"), "def run():\n    return 42\n")?;
    let database = workspace.path().join("matis.sqlite");
    migrate_database(Some(&database))?;
    let mut service = repository_service(Some(&database))?;
    let saved = service.save_folder(&root, &analyze_repository(&root)?)?;
    let name = service.list()?.into_iter().find(|p| p.id == saved.repository_id).unwrap().name;
    let before = service.get_report_facts(&saved.repository_id)?;
    world.put(Saved { workspace, name, id: saved.repository_id, revision: saved.graph_revision, facts: before });
    Ok(())
}

#[when(regex = r"^source discovery reindexes with directory permissions ([0-7]+)$")]
fn reindex(world: &mut crate::World, permissions: String) -> anyhow::Result<()> {
    let mode = u32::from_str_radix(&permissions, 8)?;
    let saved = world.get::<Saved>();
    let root = saved.workspace.path().join("repo");
    let src = root.join("src");
    let mut service = repository_service(Some(&saved.workspace.path().join("matis.sqlite")))?;
    fs::set_permissions(&src, fs::Permissions::from_mode(mode))?;
    let indexed = service.index(&saved.name, &root);
    fs::set_permissions(&src, fs::Permissions::from_mode(0o700))?;
    world.put(format!("{:#}", indexed.unwrap_err()));
    Ok(())
}

#[then("source discovery reports an inspection error and preserves the saved revision and facts")]
fn unchanged(world: &mut crate::World) -> anyhow::Result<()> {
    assert!(world.get::<String>().contains("Cannot inspect path"));
    let saved = world.get::<Saved>();
    let mut service = repository_service(Some(&saved.workspace.path().join("matis.sqlite")))?;
    assert_eq!(service.get_architecture(&saved.id)?.unwrap().graph_revision, saved.revision);
    assert_eq!(service.get_report_facts(&saved.id)?, saved.facts);
    Ok(())
}
