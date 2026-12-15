use super::*;
use crate::{domain::models::SourceFile, parsing::mutation_candidates::extract_candidates};
use anyhow::Result;
use cucumber::{given, then, when};
use serde_json::json;
use std::collections::BTreeMap;

fn source(path: &str, language: &str, data: &[u8]) -> SourceFile {
    SourceFile { path: path.into(), absolute_path: path.into(), language: language.into(), source: data.to_vec() }
}

#[when("the mutation identifier input contains unordered keys and Unicode")]
fn canonical(world: &mut crate::World) {
    world.put(canonical_json(&json!({"z": [2, {"é": "é", "a": 3}], "a": true})));
}

#[then("the mutation identifier uses compact recursively sorted JSON without escaping Unicode")]
fn ordered(world: &mut crate::World) {
    assert_eq!(world.get::<String>(), r#"{"a":true,"z":[2,{"a":3,"é":"é"}]}"#);
}

#[when("the mutation rule mappings are counted by language")]
fn counts(world: &mut crate::World) {
    let counts: BTreeMap<_, _> = rules::LANGUAGES
        .iter()
        .map(|language| {
            (
                *language,
                rules::REGISTRY
                    .iter()
                    .flat_map(|rule| &rule.mappings)
                    .filter(|mapping| mapping.language == *language)
                    .count(),
            )
        })
        .collect();

    world.put(counts);
}

#[then("the mutation catalog has 24 rules and the supported language mappings")]
fn catalog(world: &mut crate::World, step: &cucumber::gherkin::Step) {
    assert_eq!(rules::REGISTRY.len(), 24);
    let counts = world.get::<BTreeMap<&str, usize>>();
    for row in &step.table.as_ref().unwrap().rows {
        assert_eq!(counts[row[0].as_str()], row[1].parse::<usize>().unwrap());
    }
}

#[given(regex = r"^mutation settings (.+)$")]
fn settings(world: &mut crate::World, input: String) -> Result<()> {
    world.put(serde_json::from_str::<serde_json::Value>(&input)?);
    Ok(())
}

#[when("the mutation settings are validated")]
fn validate(world: &mut crate::World) {
    world.put(config::MutationConfig::from_value(world.get::<serde_json::Value>()));
}

#[then(regex = r"^the mutation selection retains (\d+) rules$")]
fn retained(world: &mut crate::World, count: usize) {
    assert_eq!(world.get::<Result<config::MutationConfig>>().as_ref().unwrap().rules.len(), count);
}

#[then("the mutation settings are rejected")]
fn rejected(world: &mut crate::World) {
    assert!(world.get::<Result<config::MutationConfig>>().is_err());
}

#[then("the mutation rule validator requires a list of known rules")]
fn strict_rules(_world: &mut crate::World) {
    assert!(rules::validate_rules_value(&json!({})).unwrap_err().to_string().contains("must be a list"));
    assert!(rules::validate_rules(&["unknown".into()]).is_err());
}

#[given(regex = r"^mutation sample language (\w+) with source (.+)$")]
fn sample(world: &mut crate::World, language: String, text: String) {
    let bytes = text.replace("\\n", "\n").into_bytes();
    world.put(source("sample", &language, &bytes));
}

#[given("mutation Python source containing invalid UTF-8")]
fn binary(world: &mut crate::World) {
    world.put(source("sample", "python", b"\xff+a"));
}

#[when("mutation candidates are extracted from the sample")]
fn extract(world: &mut crate::World) -> Result<()> {
    world.put(extract_candidates(world.get::<SourceFile>())?.len());
    Ok(())
}

#[then("the mutation sample has no candidates")]
fn none(world: &mut crate::World) {
    assert_eq!(*world.get::<usize>(), 0);
}
