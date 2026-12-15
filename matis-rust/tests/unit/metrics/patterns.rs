//! Semantic regressions for lexical patterns, generic calls, and member writes.
use matis::{
    domain::models::{ParsedRepository, SourceFile},
    metrics::resolver::resolve_connections,
    parsing::parser::parse_file,
};
use std::path::PathBuf;

use crate::World;
use cucumber::{gherkin::Step, given, then, when};

#[given(regex = r"^the metrics (rust|python) source has annotated calls$")]
fn source(world: &mut World, language: String, step: &Step) {
    world.put((language, step.docstring.as_ref().unwrap().clone()));
}

#[when("metrics resolves the annotated calls")]
fn resolve(world: &mut World) {
    let (language, source) = world.get::<(String, String)>();
    let path = if language == "rust" { "patterns.rs" } else { "patterns.py" };
    let file = parse_file(SourceFile {
        path: path.into(),
        absolute_path: PathBuf::from(path),
        language: language.clone(),
        source: source.as_bytes().to_vec(),
    })
    .unwrap();
    assert!(file.parse_error.is_none(), "{:?}", file.parse_error);
    let repository = ParsedRepository { files: vec![file] };
    let graph = resolve_connections(&repository).unwrap();
    world.put((repository, graph));
}

#[then("each annotated metrics call has exactly its indicated target")]
fn targets(world: &mut World) {
    let (_, source) = world.get::<(String, String)>();
    let (repository, graph) = world.get::<(ParsedRepository, matis::metrics::resolver::ResolvedGraph)>();
    assert!(source.contains("expect:"));
    for (index, line) in source.lines().enumerate() {
        let Some((_, expectation)) = line.split_once("expect:") else { continue };
        let expected = expectation.trim();
        let edges: Vec<_> =
            graph.connections.iter().filter(|edge| edge.line == index + 1 && edge.type_ == "CALLS").collect();
        assert_eq!(edges.len(), 1, "line {}: {line}; {edges:?}", index + 1);
        if expected == "external" {
            assert!(edges[0].target_key.starts_with("external:"), "{line}: {:?}", edges[0]);
        } else {
            let symbol = repository.files[0].symbols.iter().find(|symbol| symbol.name == expected).unwrap();
            assert_eq!(edges[0].target_key, symbol.key, "{line}");
        }
    }
}
