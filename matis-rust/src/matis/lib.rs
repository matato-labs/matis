//! Native repository analysis, graph storage, and navigation.
pub mod bootstrap;
pub mod cli;
pub mod domain;
pub mod indexer;
pub mod language_syntax;
pub mod metrics;
pub mod mutations;
pub mod parsing;
pub mod paths;
mod persistence;
pub mod services;
pub mod syntax;

#[cfg(test)]
#[path = "../../tests/bdd/world.rs"]
mod scenarios;
#[cfg(test)]
use scenarios::World;

#[cfg(test)]
fn main() {
    scenarios::run("tests/features/lib");
}
