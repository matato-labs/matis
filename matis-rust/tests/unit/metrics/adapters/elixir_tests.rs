use super::*;
use crate::{
    domain::models::{Call, SourceFile},
    metrics::adapters::adapter_for_language,
    parsing::parser::parse_file,
    syntax::walk,
};
use std::path::PathBuf;

fn file(source: &str) -> ParsedFile {
    parse_file(SourceFile {
        path: "a.ex".into(),
        absolute_path: PathBuf::from("/matis-module-tests/a.ex"),
        language: "elixir".into(),
        source: source.as_bytes().to_vec(),
    })
    .unwrap()
}
fn select_call(file: &ParsedFile, evidence: &str) -> Vec<Symbol> {
    let target = evidence.split_once('(').unwrap().0;
    let (qualifier, name) = target.rsplit_once('.').map_or((None, target), |(q, n)| (Some(q.to_owned()), n));
    let matches: Vec<_> = file.symbols.iter().filter(|s| s.name == name).cloned().collect();
    assert!(!matches.is_empty(), "Missing declaration for {target}");
    let syntax = BTreeMap::from([(file.source.path.clone(), Syntax::new(file, adapter_for_language("elixir")))]);
    let repository = ParsedRepository { files: vec![file.clone()] };
    let identity = CallableIdentity { clauses: clauses(&repository, &syntax), syntax };
    let start = String::from_utf8_lossy(&file.source.source).rfind(evidence).unwrap();
    let call = Call {
        file_path: file.source.path.clone(),
        name: name.into(),
        start_byte: start,
        end_byte: start + evidence.len(),
        line: 1,
        evidence: evidence.into(),
        bare_target: true,
        qualifier,
        relationship: "CALLS".into(),
    };
    let request = ResolutionRequest {
        file,
        call: &call,
        owner: None,
        name: call.name.clone(),
        qualifier: call.qualifier.clone(),
    };
    select(&identity, &request, matches)
}
use cucumber::{then, when};

#[then("the Elixir adapter adds one pipeline input even to a bare identifier")]
fn pipeline(world: &mut crate::World) {
    let tree = world.get::<tree_sitter::Tree>();
    let source = world.get::<(String, String)>().1.as_bytes();
    let nodes: Vec<_> = walk(tree.root_node()).collect();
    let call = nodes.iter().find(|n| text(Some(**n), source) == "run(1)").unwrap();
    let identifier = nodes
        .iter()
        .find(|n| {
            n.kind() == "identifier"
                && text(Some(**n), source) == "run"
                && n.parent().is_some_and(|p| p.kind() == "binary_operator")
        })
        .unwrap();
    assert_eq!(call_arity(Some(*call), source), Some(2));
    assert_eq!(call_arity(Some(*identifier), source), Some(1));
    assert_eq!(arity(Some(*identifier)), None);
    assert_eq!(call_arity(None, source), None);
}

#[then("the Elixir adapter excludes fallback and anonymous clauses from decisions")]
fn decisions(world: &mut crate::World) {
    let tree = world.get::<tree_sitter::Tree>();
    let source = world.get::<(String, String)>().1.as_bytes();
    let decisions: Vec<_> =
        walk(tree.root_node()).filter(|n| n.kind() == "stab_clause").map(|n| clause_decision(n, source)).collect();
    assert_eq!(decisions, [false, true, true, false, false]);
}

#[then("the Elixir adapter measures zero, two and one inputs but rejects inconsistent clauses")]
fn inputs(world: &mut crate::World) {
    let tree = world.get::<tree_sitter::Tree>();
    let source = world.get::<(String, String)>().1.as_bytes();
    let counts: Vec<_> = named_children(tree.root_node()).into_iter().map(|n| parameter_count(n, source)).collect();
    assert_eq!(counts, [Some(0), Some(2), Some(1), None]);
}

#[then("the Elixir adapter treats only alias and import as imports")]
fn imports(world: &mut crate::World) {
    let tree = world.get::<tree_sitter::Tree>();
    let source = world.get::<(String, String)>().1.as_bytes();
    let actual: Vec<_> = named_children(tree.root_node()).into_iter().map(|n| is_import_node(n, source)).collect();
    assert_eq!(actual, [true, true, false, false]);
}

#[when("the adapter determines the Elixir alias path")]
fn path(world: &mut crate::World) {
    let input = world.get::<String>();
    world.put(import_path(input));
}

#[when("the Elixir adapter indexes function clauses")]
fn clauses_in_file(world: &mut crate::World) {
    world.put(file(&world.get::<(String, String)>().1));
}

#[then(expr = "the Elixir adapter selects {int} clause(s) for {string}")]
fn selected_clauses(world: &mut crate::World, count: usize, call: String) {
    assert_eq!(select_call(world.get(), &call).len(), count);
}
