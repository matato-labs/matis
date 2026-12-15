use super::{config::MutationConfig, matching};
use anyhow::Result;
use cucumber::{given, then, when};
use serde_json::{Value, json};

#[given(regex = r"^mutation source glob (\S+)$")]
fn glob(world: &mut crate::World, pattern: String) {
    world.put(pattern);
}

#[when(regex = r"^the mutation target checks (\S+)$")]
fn matches(world: &mut crate::World, path: String) {
    world.put(matching::matches(&path, world.get::<String>()));
}

#[then(regex = r"^the mutation target match is (true|false)$")]
fn matched(world: &mut crate::World, expected: bool) {
    assert_eq!(*world.get::<bool>(), expected);
}

#[when(regex = r"^mutation targets report (\w+) and (\w+)$")]
fn outcomes(world: &mut crate::World, first: String, second: String) {
    let mut targets = [first, second].map(|outcome| json!({"outcome": outcome}));
    let forward = super::runner::combined_outcome(&targets);
    targets.reverse();
    world.put([forward, super::runner::combined_outcome(&targets)]);
}

#[then(regex = r"^the mutation outcome is (\w+) in either order$")]
fn priority(world: &mut crate::World, expected: String) {
    assert_eq!(*world.get::<[&str; 2]>(), [expected.as_str(); 2]);
}

fn target() -> Value {
    json!({"sources":["src/**"],"command":["true"]})
}

#[given(regex = r#"^a mutation target named "(.*)"$"#)]
fn named(world: &mut crate::World, name: String) {
    world.put(json!({"targets":{name:target()}}));
}

#[given("mutation targets z and a in that order")]
fn declared(world: &mut crate::World) {
    world.put(json!({"targets":{"z":target(),"a":target()}}));
}

#[given(regex = r"^mutation target unit overrides (\w+) with (.+)$")]
fn field(world: &mut crate::World, key: String, value: String) -> Result<()> {
    let mut settings = target();
    settings[key] = serde_json::from_str(&value)?;
    world.put(json!({"targets":{"unit":settings}}));
    Ok(())
}

#[then("mutation targets stay in declaration order with a 120 second default")]
fn order(world: &mut crate::World) {
    let settings = world.get::<Result<MutationConfig>>().as_ref().unwrap();
    assert_eq!(settings.targets.keys().collect::<Vec<_>>(), vec!["z", "a"]);
    assert_eq!(settings.targets["z"].timeout_seconds.as_u64(), Some(120));
}

#[then("the mutation settings are accepted")]
fn accepted(world: &mut crate::World) {
    assert!(world.get::<Result<MutationConfig>>().is_ok());
}

#[when("the mutation project configuration is validated")]
fn project(world: &mut crate::World) {
    use crate::metrics::config::validate_project_config;
    world.put(validate_project_config(&json!({"mutations":world.get::<Value>()})).map_err(|e| e.to_string()));
}

#[then("mutation project defaults are the project root and 120 seconds")]
fn defaults(world: &mut crate::World) {
    let value = world.get::<Result<Value, String>>().as_ref().unwrap();
    assert_eq!(value["mutations"]["targets"]["unit"]["cwd"], ".");
    assert_eq!(value["mutations"]["targets"]["unit"]["timeoutSeconds"], 120);
}

#[then(regex = r"^the mutation project error identifies (\w+) as (\w+)$")]
fn diagnostic(world: &mut crate::World, key: String, expected: String) {
    let error = world.get::<Result<Value, String>>().as_ref().unwrap_err();
    assert!(error.contains(&format!("mutations.targets.unit.{key}")));
    assert!(error.contains(&format!("type={expected}")));
}
