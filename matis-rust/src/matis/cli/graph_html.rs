//! Export one portable graph. The browser never opens SQLite or the source tree.
mod model;
use super::options::{Options, usage};
use crate::{domain::navigation::ProjectSelector, paths::absolute_path};
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::{io::Write, path::Path, process::Command};

pub(super) fn run(args: &clap::ArgMatches, selection: &Options) -> Result<i32> {
    let output = Path::new(args.get_one::<String>("output").unwrap());
    if !matches!(output.extension().and_then(|s| s.to_str()), Some("html" | "htm")) {
        return Err(usage("graph html", "--output must end in .html or .htm"));
    }
    let graph = load(args, selection)?;
    let data = model::build(&graph)?;
    let mut temporary = tempfile::NamedTempFile::new_in(output.parent().unwrap())?;
    write!(
        temporary,
        include_str!("graph_html/template.html"),
        style = include_str!("graph_html/graph.css"),
        data = serde_json::to_string(&data)?.replace('<', "\\u003c"),
        projection = include_str!("graph_html/projection.js"),
        layout = include_str!("graph_html/layout.js"),
        canvas = include_str!("graph_html/canvas.js"),
        viewer = include_str!("graph_html/viewer.js")
    )?;
    temporary.persist(output).with_context(|| format!("Cannot write {}", output.display()))?;
    println!("{}", output.display());
    if args.get_flag("open") {
        open(output)?;
    }
    Ok(0)
}

fn load(args: &clap::ArgMatches, selection: &Options) -> Result<Value> {
    let root = absolute_path(Path::new(args.get_one::<String>("folder").unwrap()))?;
    let project = selection.values.get("--project");
    if project.is_some() && args.value_source("folder") == Some(clap::parser::ValueSource::CommandLine) {
        return Err(usage("graph html", "Choose either --project or --folder"));
    }
    if !args.get_flag("saved") && project.is_none() && !selection.has("--revision") {
        return crate::indexer::analyze_repository(&root);
    }
    let selector = project.map_or(ProjectSelector::Directory(&root), |name| ProjectSelector::Name(name));
    let graph = crate::bootstrap::repository_service(None)?.viewer_graph(selector)?;
    if let Some(expected) = selection.values.get("--revision") {
        ensure!(graph["graphRevision"] == expected.as_str(), "Graph revision changed; refresh the selection");
    }
    Ok(graph)
}

fn open(output: &Path) -> Result<()> {
    let launcher = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    let status = Command::new(launcher)
        .arg(output.canonicalize()?)
        .status()
        .with_context(|| format!("Cannot run {launcher}; open {} manually", output.display()))?;
    ensure!(status.success(), "Browser launch failed; open {} manually", output.display());
    Ok(())
}
