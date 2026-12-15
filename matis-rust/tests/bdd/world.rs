#[path = "mutation_target.rs"]
pub mod mutation_target;

use cucumber::{StatsWriter as _, World as _, cli, tag::Ext as _};
use std::any::{Any, TypeId, type_name};
use std::collections::HashMap;

/// Each scenario owns its fixtures and observations, keyed by their concrete type.
#[derive(Default, Debug, cucumber::World)]
pub struct World {
    state: HashMap<TypeId, Box<dyn Any>>,
}

impl World {
    pub fn put<T: 'static>(&mut self, value: T) {
        self.state.insert(TypeId::of::<T>(), Box::new(value));
    }

    #[track_caller]
    pub fn get<T: 'static>(&self) -> &T {
        self.state.get(&TypeId::of::<T>()).and_then(|v| v.downcast_ref()).unwrap_or_else(|| missing::<T>())
    }

    #[track_caller]
    pub fn get_mut<T: 'static>(&mut self) -> &mut T {
        self.state.get_mut(&TypeId::of::<T>()).and_then(|v| v.downcast_mut()).unwrap_or_else(|| missing::<T>())
    }

    #[track_caller]
    pub fn take<T: 'static>(&mut self) -> T {
        *self.state.remove(&TypeId::of::<T>()).and_then(|v| v.downcast().ok()).unwrap_or_else(|| missing::<T>())
    }
}

fn missing<T>() -> ! {
    panic!("No scenario state for {}", type_name::<T>())
}

#[derive(clap::Args)]
struct Options {
    /// Include manual timing scenarios in the selection.
    #[arg(long)]
    include_manual: bool,
}

pub fn run(features: &str) {
    mutation_target::run_if_requested();
    let mut cli = cli::Opts::<_, _, _, Options>::parsed();
    // Cucumber's built-in filters override filter_run. Apply them together so
    // selecting a domain cannot enable timing checks or unsupported platforms.
    let names = cli.re_filter.take();
    let selection = cli.tags_filter.take();
    let manual = cli.custom.include_manual;
    let suite = World::cucumber().fail_on_skipped().with_cli(cli);
    // Matis starts its own Tokio runtime for database work.
    let result = futures::executor::block_on(suite.filter_run(features, move |feature, rule, scenario| {
        let tags = feature.tags.iter().chain(rule.into_iter().flat_map(|r| &r.tags)).chain(&scenario.tags);
        (manual || !tags.clone().any(|tag| tag == "manual"))
            && (cfg!(unix) || !tags.clone().any(|tag| tag == "unix"))
            && names.as_ref().is_none_or(|re| re.is_match(&scenario.name))
            && selection.as_ref().is_none_or(|expr| expr.eval(tags))
    }));
    assert!(!result.execution_has_failed(), "Cucumber scenarios failed");
    assert!(result.passed_steps() > 0, "No steps matched in {features}");
}
