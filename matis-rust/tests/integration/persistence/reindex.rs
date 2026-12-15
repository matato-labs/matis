//! Reindexing replaces saved facts instead of accumulating stale files and connections.
use crate::World;
use crate::support::project;
use cucumber::{given, then, when};
use matis::domain::repositories::GraphDto;
use matis::{
    bootstrap::{navigation_service, repository_service},
    domain::repositories::RepositoryError,
    indexer::analyze_repository,
    metrics::report::build_artifact_report,
};
use project::Project;
use serde_json::json;
use std::fs;

#[given("a saved folder with a call and a mutation candidate")]
fn indexed(world: &mut World) -> anyhow::Result<()> {
    let project = Project::new("def brew():\n    return 1 < 2\n\ndef serve():\n    return brew()\n");
    let mut service = repository_service(Some(&project.database))?;
    let registered = service.list()?.remove(0);
    let before = service.get_report_facts(&registered.id)?.unwrap();
    assert!(!before["edges"].as_array().unwrap().is_empty());
    assert!(!before["mutationCandidates"].as_array().unwrap().is_empty());

    let original_report = build_artifact_report(&project.graph)?;
    assert_eq!(service.saved_folder_report(&project.root)?, original_report);
    assert_eq!(json!(service.saved_folder_candidates(&project.root)?), before["mutationCandidates"]);
    world.put((original_report, before));
    world.put(project.saved.clone());
    world.put(project);
    Ok(())
}

#[when("the saved folder source changes to roast")]
fn change(world: &mut World) {
    let project = world.get::<Project>();
    fs::write(project.root.join("brew.py"), "def roast():\n    pass\n").unwrap();
}

#[then("saved folder reads still return the original analysis")]
fn original(world: &mut World) -> anyhow::Result<()> {
    let project = world.get::<Project>();
    let mut service = repository_service(Some(&project.database))?;
    let (original_report, before) = world.get::<(serde_json::Value, serde_json::Value)>();
    assert_eq!(&service.saved_folder_report(&project.root)?, original_report);
    assert_eq!(json!(service.saved_folder_candidates(&project.root)?), before["mutationCandidates"]);

    Ok(())
}

#[when("the saved folder is reindexed")]
fn reindex(world: &mut World) -> anyhow::Result<()> {
    let project = world.get::<Project>();
    let mut service = repository_service(Some(&project.database))?;
    let registered = service.list()?.remove(0);
    let changed = service.index(&registered.name, &project.root)?;
    assert_eq!(changed.repository_id, registered.id);

    assert_ne!(changed.graph_revision, world.get::<GraphDto>().graph_revision);
    world.put(changed);
    Ok(())
}

#[then("the saved folder contains only roast and no stale calls or candidates")]
fn roast(world: &mut World) -> anyhow::Result<()> {
    let project = world.get::<Project>();
    let changed = world.get::<GraphDto>();
    let mut service = repository_service(Some(&project.database))?;
    let registered = service.list()?.remove(0);
    assert_eq!((changed.stats.files, changed.stats.callables), (1, 1));
    let mut navigation = navigation_service(Some(&registered.id), None, Some(&project.database))?;
    assert!(navigation.show(project.key("brew")).is_err());
    assert_eq!(navigation.find("roast", 10)?["nodes"].as_array().unwrap().len(), 1);
    assert!(navigation.show(project.key("serve")).is_err());
    drop(navigation);
    let facts = service.get_report_facts(&registered.id)?.unwrap();
    for field in ["edges", "mutationCandidates"] {
        assert_eq!(facts[field], json!([]), "stale {field} after source replacement");
    }

    Ok(())
}

#[then("saved folder reads match the current sources")]
fn current(world: &mut World) -> anyhow::Result<()> {
    let project = world.get::<Project>();
    let mut service = repository_service(Some(&project.database))?;
    let registered = service.list()?.remove(0);
    let facts = service.get_report_facts(&registered.id)?.unwrap();
    assert_eq!(json!(service.saved_folder_candidates(&project.root)?), facts["mutationCandidates"]);
    assert_eq!(
        service.saved_folder_report(&project.root)?,
        build_artifact_report(&analyze_repository(&project.root)?)?
    );

    Ok(())
}

#[when("the saved folder loses its last source")]
fn delete(world: &mut World) {
    let project = world.get::<Project>();
    fs::remove_file(project.root.join("brew.py")).unwrap();
}

#[then("reopening the saved folder finds only its root hierarchy")]
fn reopened(world: &mut World) -> anyhow::Result<()> {
    let project = world.get::<Project>();
    let empty = world.get::<GraphDto>();
    let registered = &project.saved;
    assert_eq!((empty.stats.files, empty.stats.callables, empty.stats.nodes, empty.stats.edges), (0, 0, 2, 1));
    let mut reopened = repository_service(Some(&project.database))?;
    let projects = reopened.list()?;
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0].id, registered.repository_id);
    let facts = reopened.get_report_facts(&registered.repository_id)?.unwrap();
    assert_eq!(facts["graphRevision"], empty.graph_revision);
    for field in ["edges", "imports", "diagnostics", "mutationCandidates"] {
        assert_eq!(facts[field], json!([]), "stale {field}");
    }

    Ok(())
}

#[when("a remote registration resembles the saved folder")]
fn remote(world: &mut World) -> anyhow::Result<()> {
    let project = world.get::<Project>();
    let mut service = repository_service(Some(&project.database))?;
    service.register(&json!({"name": "Remote", "location": format!("https://{}", project.root.display())}))?;

    Ok(())
}

#[when("a local folder is registered without indexing")]
fn unindexed(world: &mut World) -> anyhow::Result<()> {
    let project = world.get::<Project>();
    let mut service = repository_service(Some(&project.database))?;
    let unindexed_root = project.root.join("unindexed");
    service.register(&json!({"name": "Unindexed", "location": unindexed_root}))?;

    Ok(())
}

#[then("both saved folder reads require indexing")]
fn require_index(world: &mut World) -> anyhow::Result<()> {
    let project = world.get::<Project>();
    let mut service = repository_service(Some(&project.database))?;
    let unindexed_root = project.root.join("unindexed");
    for error in [
        service.saved_folder_report(&unindexed_root).unwrap_err(),
        service.saved_folder_candidates(&unindexed_root).unwrap_err(),
    ] {
        assert_eq!(error.downcast_ref::<RepositoryError>().unwrap().status, 409);
        assert_eq!(error.to_string(), "Repository has no indexed graph; run matis index first");
    }

    Ok(())
}

#[when("another registration points to the same saved folder")]
fn duplicate(world: &mut World) -> anyhow::Result<()> {
    let project = world.get::<Project>();
    let mut service = repository_service(Some(&project.database))?;
    service.register(&json!({"name": "Duplicate", "location": project.root.join(".")}))?;

    Ok(())
}

#[then("both saved folder reads reject ambiguous and missing folders")]
fn ambiguous(world: &mut World) -> anyhow::Result<()> {
    let project = world.get::<Project>();
    let mut service = repository_service(Some(&project.database))?;
    let missing = project.root.join("missing");
    for error in [
        service.saved_folder_report(&project.root).unwrap_err(),
        service.saved_folder_candidates(&project.root).unwrap_err(),
        service.saved_folder_report(&missing).unwrap_err(),
        service.saved_folder_candidates(&missing).unwrap_err(),
    ] {
        assert_eq!(error.to_string(), "Expected one indexed project at this folder; run matis index first");
    }
    Ok(())
}
