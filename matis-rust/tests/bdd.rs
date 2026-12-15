//! Public behavior, including the CLI and external tools.
#[path = "bdd/world.rs"]
mod scenarios;
use scenarios::World;
#[path = "unit/metrics/mod.rs"]
mod metrics;
#[path = "bdd/release.rs"]
mod release;
#[path = "bdd/viewer.rs"]
mod viewer;

fn main() {
    scenarios::run("tests/features/external");
}

#[path = "integration/architecture.rs"]
mod architecture;
#[path = "integration/cli/mod.rs"]
mod cli;
#[path = "integration/pipeline/comparison.rs"]
mod comparison;
#[path = "integration/mutations/mod.rs"]
mod mutations;
#[path = "integration/pipeline/nested_try_catches.rs"]
mod nested_try_catches;
#[path = "integration/persistence/parity_inventory.rs"]
mod parity_inventory;
#[path = "integration/parsing/mod.rs"]
mod parsing;
#[path = "integration/persistence/mod.rs"]
mod persistence;
#[path = "integration/services/mod.rs"]
mod services;
#[path = "integration/support/bdd.rs"]
mod support;
