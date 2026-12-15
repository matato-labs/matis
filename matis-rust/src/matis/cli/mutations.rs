//! Mutation manifests are derived only. Never save a graph or change source.
use super::options::Options;
use crate::mutations::{candidates::collect_candidates, config, report::build_candidate_report, rules::REGISTRY};
use anyhow::Result;
use serde_json::{Value, json};
use std::path::Path;

fn output(options: &Options) -> Result<Value> {
    if options.has("--rules") {
        return Ok(json!({"rules": &*REGISTRY}));
    }
    let root = crate::paths::absolute_path(Path::new(options.get("--folder", ".")))?;
    let project = crate::metrics::config::load_project_config(&root)?;
    let config = config::from_project(&project)?;
    let candidates = if options.has("--saved") {
        crate::bootstrap::repository_service(None)?.saved_folder_candidates(&root)?
    } else {
        collect_candidates(&root)?
    };
    build_candidate_report(&root, &candidates, &config)
}

/// Print the rule catalog or verified manifests, or dispatch a mutation run.
///
/// Manifest generation reads fresh or saved candidates without saving a graph
/// or editing sources. The `run` subcommand executes trusted commands and writes
/// results while temporarily editing sources. Return its status, or 0 after
/// printing JSON. Reject `--rules` with a subcommand; propagate configuration,
/// database, filesystem, and candidate-validation errors to the CLI boundary.
pub fn run(matches: &clap::ArgMatches) -> Result<i32> {
    let options = Options::from_matches("mutations", matches);
    if let Some(("run", child)) = matches.subcommand() {
        if options.has("--rules") {
            return Err(super::options::usage("mutations", "--rules cannot be combined with a subcommand"));
        }
        return super::mutation_run::run(&options, child);
    }
    println!("{}", serde_json::to_string_pretty(&output(&options)?)?);
    Ok(0)
}

#[cfg(test)]
#[path = "../../../tests/integration/cli/mutations.rs"]
mod integration_tests;

#[cfg(test)]
mod tests {
    use super::*;
    pub(super) fn options(args: &[String]) -> Result<Options> {
        let matches = super::super::schema::cli()
            .try_get_matches_from(["matis", "mutations"].into_iter().chain(args.iter().map(String::as_str)))?;
        Ok(Options::from_matches("mutations", matches.subcommand_matches("mutations").unwrap()))
    }
    use cucumber::{then, when};
    #[when(regex = r"^CLI parses mutations arguments (.+)$")]
    fn parse(world: &mut crate::World, args: String) {
        world.put(options(&args.split_whitespace().map(String::from).collect::<Vec<_>>()));
    }
    #[then(regex = r"^CLI mutations uses folder (.+)$")]
    fn folder(world: &mut crate::World, path: String) {
        assert_eq!(world.get::<Result<Options>>().as_ref().unwrap().get("--folder", "."), path);
    }
    #[then("CLI mutations reads saved candidates")]
    fn saved(world: &mut crate::World) {
        assert!(world.get::<Result<Options>>().as_ref().unwrap().has("--saved"));
    }
    #[then("CLI mutations does not produce runnable options")]
    fn not_runnable(world: &mut crate::World) {
        assert!(world.get::<Result<Options>>().is_err());
    }
    #[then("CLI mutations lists the complete rule registry")]
    fn registry(world: &mut crate::World) {
        assert_eq!(output(world.get::<Result<Options>>().as_ref().unwrap()).unwrap(), json!({"rules": &*REGISTRY}));
    }
    #[when("CLI renders detailed mutations help")]
    fn help(world: &mut crate::World) {
        let mut cli = super::super::schema::cli();
        world.put(cli.find_subcommand_mut("mutations").unwrap().render_long_help().to_string());
    }
    #[then("CLI describes the rule ID list")]
    fn rules(world: &mut crate::World) {
        assert!(world.get::<String>().contains("mutations.rules is a list of rule IDs"));
    }
}
