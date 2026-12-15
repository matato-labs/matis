use super::*;
use crate::{
    domain::{models::SourceFile, mutation_candidates::MutationCandidate},
    parsing::mutation_candidates::extract_candidates,
};
use anyhow::Result;
use cucumber::{given, then, when};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests")
}
fn read_json(path: impl AsRef<Path>) -> Value {
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}
fn source(path: &str, language: &str, data: &[u8]) -> SourceFile {
    SourceFile { path: path.into(), absolute_path: path.into(), language: language.into(), source: data.to_vec() }
}
fn candidates(root: &Path, items: &[Value]) -> Result<Vec<Value>> {
    let paths: BTreeSet<_> =
        items.iter().map(|item| (item["path"].as_str().unwrap(), item["language"].as_str().unwrap())).collect();
    let mut result = Vec::new();
    for (path, language) in paths {
        result.extend(extract_candidates(&source(path, language, &std::fs::read(root.join(path))?))?);
    }
    result.sort_by(|a, b| {
        (
            a["path"].as_str(),
            a["span"]["startByte"].as_i64(),
            a["span"]["endByte"].as_i64(),
            a["kind"].as_str(),
            a["id"].as_str(),
        )
            .cmp(&(
                b["path"].as_str(),
                b["span"]["startByte"].as_i64(),
                b["span"]["endByte"].as_i64(),
                b["kind"].as_str(),
                b["id"].as_str(),
            ))
    });
    Ok(result)
}

#[then("mutation candidates and Markdown match the coffee snapshots in every language")]
fn all_coffee_candidate_and_markdown_snapshots(_world: &mut crate::World) -> Result<()> {
    for language in rules::LANGUAGES {
        let graph = read_json(fixtures().join(format!("snapshots/coffee/{language}/graph.json")));
        let root = fixtures().join(format!("code_samples/{language}"));
        let expected = graph["mutationCandidates"].as_array().unwrap();
        let files: Vec<_> =
            graph["nodes"].as_array().unwrap().iter().filter(|node| node["kind"] == "file").cloned().collect();
        let found = candidates(&root, &files)?;
        assert_eq!(&found, expected, "candidate snapshot for {language}");
        let cli = read_json(fixtures().join(format!("snapshots/coffee/{language}/cli.json")));
        let markdown = cli["report-markdown"]["output"].as_str().unwrap();
        let expected = markdown.split_once("## Mutation candidates").map(|(_, rest)| rest).unwrap_or("");
        let actual = report::render_candidates_markdown(&json!({"mutationCandidates": found}));
        assert_eq!(
            format!("{actual}\n").strip_prefix("## Mutation candidates").unwrap_or(""),
            expected,
            "Markdown {language}"
        );
    }
    Ok(())
}

#[then("mutation reports match the application and operator snapshots in every language")]
fn all_manifest_snapshots(_world: &mut crate::World) -> Result<()> {
    let selected = config::MutationConfig {
        rules: rules::REGISTRY.iter().map(|rule| rule.id.clone()).collect(),
        ..Default::default()
    };
    let samples = rules::LANGUAGES.iter().flat_map(|language| [false, true].map(|operators| (*language, operators)));
    for (language, operators) in samples {
        let (sample, suffix) =
            if operators { (format!("mutations/{language}"), "-operators") } else { (language.to_string(), "") };
        let root = fixtures().join(format!("code_samples/{sample}"));
        let expected = read_json(fixtures().join(format!("snapshots/mutations/{language}{suffix}.json")));
        let found = candidates(&root, expected["mutations"].as_array().unwrap())?;
        let actual = report::build_mutation_report(&root, &json!({"mutationCandidates": found}), &selected)?;
        assert_eq!(actual, expected, "manifest snapshot for {sample}");
    }
    Ok(())
}

fn temp_candidates(data: &[u8], language: &str) -> Result<(tempfile::TempDir, Vec<MutationCandidate>)> {
    let dir = tempfile::tempdir()?;
    std::fs::write(dir.path().join("sample"), data)?;
    let found = extract_candidates(&source("sample", language, data))?
        .into_iter()
        .map(serde_json::from_value)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok((dir, found))
}

struct Sample {
    dir: tempfile::TempDir,
    candidates: Vec<MutationCandidate>,
}

#[given(regex = r"^mutation candidates from (\w+) expression (.+)$")]
fn expression(world: &mut crate::World, language: String, text: String) -> Result<()> {
    let (dir, candidates) = temp_candidates(text.replace("\\n", "\n").as_bytes(), &language)?;
    world.put(Sample { dir, candidates });
    Ok(())
}

#[given("a mutation candidate inside a Python function")]
fn function(world: &mut crate::World) -> Result<()> {
    expression(world, "python".into(), "def brew(a):\n    return a + 2\n".into())?;
    assert_eq!(world.get::<Sample>().candidates.len(), 1);
    Ok(())
}

#[given(regex = r"^the mutation candidate has a forged (\w+)$")]
fn forged(world: &mut crate::World, field: String) -> Result<()> {
    let sample = world.get_mut::<Sample>();
    let mut value = serde_json::to_value(&sample.candidates[0])?;
    match field.as_str() {
        "span" | "expressionSpan" => value[&field]["startByte"] = json!(-1),
        "callable" => value[&field] = Value::Null,
        "kind" => value[&field] = json!("logical"),
        _ => value[&field] = json!("forged"),
    }
    sample.candidates[0] = serde_json::from_value(value)?;
    Ok(())
}

#[given(regex = r"^the mutation source is (changed|missing)$")]
fn stale(world: &mut crate::World, state: String) -> Result<()> {
    let path = world.get::<Sample>().dir.path().join("sample");
    if state == "changed" {
        std::fs::write(path, b"# changed\n")?;
    } else {
        std::fs::remove_file(path)?;
    }
    Ok(())
}

#[given(regex = r#"^the mutation candidate refers to "(.*)"$"#)]
fn set_path(world: &mut crate::World, path: String) {
    world.get_mut::<Sample>().candidates[0].path = path;
}

#[cfg(unix)]
#[given("the mutation candidate links to an external source")]
fn link(world: &mut crate::World) -> Result<()> {
    let outside = tempfile::tempdir()?;
    std::fs::write(outside.path().join("source"), b"a+b")?;
    let sample = world.get_mut::<Sample>();
    std::os::unix::fs::symlink(outside.path().join("source"), sample.dir.path().join("link"))?;
    sample.candidates[0].path = "link".into();
    world.put(outside);
    Ok(())
}

#[given("the mutation candidates appear twice")]
fn repeat(world: &mut crate::World) {
    let items = &mut world.get_mut::<Sample>().candidates;
    items.extend_from_within(..);
}

type Generation = Result<Vec<manifests::MutationManifest>>;

#[when(regex = r"^mutation manifests are generated with (no rules|all rules|addition to subtraction)$")]
fn generate(world: &mut crate::World, selection: String) {
    let selected = match selection.as_str() {
        "all rules" => rules::REGISTRY.iter().map(|rule| rule.id.clone()).collect(),
        "addition to subtraction" => vec!["arithmetic.add-to-subtract".into()],
        _ => Vec::new(),
    };
    let sample = world.get::<Sample>();
    world.put(manifests::generate_manifests(sample.dir.path(), &sample.candidates, &selected));
}

#[then("mutation manifest generation fails")]
fn failure(world: &mut crate::World) {
    assert!(world.get::<Generation>().is_err());
}

#[then(regex = r"^mutation manifest generation reports (.+)$")]
fn diagnostic(world: &mut crate::World, expected: String) {
    let error = world.get::<Generation>().as_ref().unwrap_err().to_string();
    assert!(error.starts_with(&expected), "{error}");
}

#[then("the mutation manifest contains only one subtraction replacement")]
fn unique(world: &mut crate::World) {
    let items = world.get::<Generation>().as_ref().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].replacement, "-");
}

#[when("mutation candidate JSON is validated without rules")]
fn validate(world: &mut crate::World) -> Result<()> {
    let sample = world.get::<Sample>();
    let value = serde_json::to_value(&sample.candidates[0])?;
    let mut malformed = vec![json!([]), json!(null), json!({}), json!({"id":"invalid"})];
    for field in ["span", "expressionSpan", "callable"] {
        let mut invalid = value.clone();
        invalid[field] = json!([]);
        malformed.push(invalid);
    }
    let root = sample.dir.path();
    let errors = malformed
        .into_iter()
        .map(|invalid| manifests::generate_manifest_values(root, &[invalid], &[]))
        .collect::<Vec<_>>();
    let mut extra = value;
    extra["future"] = json!(true);
    let extended = manifests::generate_manifest_values(root, &[extra], &[])?;
    world.put(errors);
    world.put(extended);
    Ok(())
}

#[then("mutation candidates require valid records and nested fields but allow extra fields")]
fn schema(world: &mut crate::World) {
    for result in world.get::<Vec<Result<Vec<Value>>>>() {
        assert!(result.is_err());
    }
    assert!(world.get::<Vec<Value>>().is_empty());
}

#[then("mutation generation accepts an empty list without a source root but not a missing candidate list")]
fn empty(world: &mut crate::World) -> Result<()> {
    let root = world.get::<Sample>().dir.path();
    assert!(manifests::generate_manifests(&root.join("absent"), &[], &[])?.is_empty());
    assert!(report::build_mutation_report(root, &json!({}), &config::MutationConfig::default()).is_err());
    Ok(())
}
