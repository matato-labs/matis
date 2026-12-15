use super::*;
use crate::domain::models::{Import, Inheritance, SourceFile};
use std::path::PathBuf;

fn symbol(identity: (&str, &str, &str), declaration: (&str, usize, usize)) -> Symbol {
    let (key, name, parent) = identity;
    let (kind, start, end) = declaration;
    Symbol {
        key: key.into(),
        name: name.into(),
        parent_key: parent.into(),
        kind: kind.into(),
        file_path: "a.py".into(),
        language: "python".into(),
        qualified_name: name.into(),
        start_byte: start,
        end_byte: end,
        start_line: 1,
        end_line: 1,
        start_column: 0,
        end_column: 0,
        signature: None,
        visibility: None,
        decorators: vec![],
        complexity: None,
        line_count: None,
        parameter_count: None,
    }
}
fn file(source: &str, symbols: Vec<Symbol>) -> ParsedFile {
    ParsedFile {
        source: SourceFile {
            path: "a.py".into(),
            absolute_path: PathBuf::from("a.py"),
            language: "python".into(),
            source: source.as_bytes().to_vec(),
        },
        content_hash: String::new(),
        parse_error: None,
        symbols,
        imports: vec![],
        calls: vec![],
        inheritances: vec![],
    }
}
fn call(start: usize, end: usize, name: &str) -> Call {
    Call {
        file_path: "a.py".into(),
        name: name.into(),
        start_byte: start,
        end_byte: end,
        line: 1,
        evidence: format!("{name}()"),
        bare_target: true,
        qualifier: None,
        relationship: "CALLS".into(),
    }
}
fn resolver(file: ParsedFile) -> CallResolver {
    CallResolver::new(&ParsedRepository { files: vec![file] })
}

fn full_walk_import<'a>(syntax: &'a Syntax, line: usize, query: Option<&str>) -> Option<Node<'a>> {
    let mut candidates: Vec<_> = syntax
        .nodes()
        .into_iter()
        .filter(|node| {
            node.start_position().row + 1 == line && syntax.adapter.is_import_node_with_source(*node, &syntax.source)
        })
        .collect();
    if let Some(query) = query {
        let exact: Vec<_> = candidates
            .iter()
            .copied()
            .filter(|node| syntax.text(*node).trim().trim_end_matches(';') == query.trim().trim_end_matches(';'))
            .collect();
        if !exact.is_empty() {
            candidates = exact;
        }
    }
    if candidates.len() == 1 { Some(candidates[0]) } else { None }
}

fn assert_import_lookup_matches_walk(syntax: &Syntax, language: &str, line: usize) {
    let candidates: Vec<_> = syntax
        .nodes()
        .into_iter()
        .filter(|node| {
            node.start_position().row + 1 == line && syntax.adapter.is_import_node_with_source(*node, &syntax.source)
        })
        .collect();
    let spellings: Vec<_> = candidates.iter().map(|node| syntax.text(*node)).collect();
    for query in [None, Some("unknown import")].into_iter().chain(spellings.iter().map(|s| Some(s.as_str()))) {
        let expected = full_walk_import(syntax, line, query);
        assert_eq!(syntax.import_node(line, query), expected, "{language}:{line}:{query:?}");
    }
}

use cucumber::{gherkin::Step, given, then, when};

#[given(regex = r"^resolution reads imports from (\w+)$")]
fn imports(world: &mut crate::World, language: String, step: &Step) {
    let source = step.docstring.as_ref().unwrap().trim_start();
    let mut parsed = file(source, vec![]);
    parsed.source.language = language.clone();
    world.put((language, parsed, source.lines().count()));
}

#[when("resolution indexes import locations")]
fn index_imports(world: &mut crate::World) {
    let (language, parsed, count) = world.take::<(String, ParsedFile, usize)>();
    let syntax = Syntax::new(&parsed, get_resolution_adapter(&language));
    world.put((language, syntax, count));
}

#[then("resolution agrees with a full walk for exact, unknown and absent imports on and beyond every line")]
fn check_index(world: &mut crate::World) {
    let (language, syntax, count) = world.get::<(String, Syntax, usize)>();
    (0..=*count + 1).for_each(|line| assert_import_lookup_matches_walk(syntax, language, line));
}

#[given("resolution has these declarations")]
fn declarations(world: &mut crate::World, step: &Step) {
    let symbols = step
        .table
        .as_ref()
        .unwrap()
        .rows
        .iter()
        .skip(1)
        .map(|row| symbol((&row[0], &row[1], &row[2]), (&row[3], row[4].parse().unwrap(), row[5].parse().unwrap())))
        .collect();
    world.put(file("", symbols));
}

#[when(regex = r"^resolution seeks the owner of a call from (\d+) to (\d+)$")]
fn owner(world: &mut crate::World, start: usize, end: usize) {
    let resolver = resolver(world.take::<ParsedFile>());
    world.put(resolver.owner(&call(start, end, "f")).map(|s| s.key.clone()));
}

#[then(regex = r"^resolution identifies call owner (\w+)$")]
fn check_owner(world: &mut crate::World, expected: String) {
    assert_eq!(world.get::<Option<String>>().as_deref().unwrap_or("none"), expected);
}

#[when("resolution indexes the declarations")]
fn index_declarations(world: &mut crate::World) {
    let file = world.take::<ParsedFile>();
    world.put(resolver(file));
}

#[then("resolution stops after both ancestors and selects local run inside owner and global run outside")]
fn lexical_scope(world: &mut crate::World) {
    let resolver = world.get::<CallResolver>();
    let owner = &resolver.files["a.py"].symbols[0];
    assert_eq!(owner.key, "owner");
    assert_eq!(resolver.ancestors(Some(owner)).len(), 2);
    assert_eq!(resolver.lexical(&resolver.files["a.py"], "run", Some(owner))[0].key, "local");
    assert_eq!(resolver.lexical(&resolver.files["a.py"], "run", None)[0].key, "global");
}

#[then("resolution finds only the hidden function and only with fallback enabled")]
fn fallback(world: &mut crate::World) {
    let resolver = world.get::<CallResolver>();
    let call = call(0, 0, "run");
    let request = ResolutionRequest {
        file: &resolver.files["a.py"],
        call: &call,
        owner: None,
        name: "run".into(),
        qualifier: None,
    };
    assert!(resolver.named(&request, false).is_empty());
    assert_eq!(resolver.named(&request, true).iter().map(|s| s.key.as_str()).collect::<Vec<_>>(), ["hidden"]);
}

#[given("resolution sees run reassigned before a call and a hidden run function elsewhere")]
fn reassigned(world: &mut crate::World) {
    let source = "run = replacement\nrun()\n";
    world.put(file(source, vec![symbol(("hidden", "run", "elsewhere"), ("function", 0, 0))]));
    let start = source.rfind("run()").unwrap();
    world.put(call(start, start + 5, "run"));
}

#[then("resolution does not fall back to the hidden function for the reassigned call")]
fn no_fallback(world: &mut crate::World) {
    assert!(world.get::<CallResolver>().resolve(world.get::<Call>(), None).is_empty());
}

#[given("resolution finds a missing import, a base class and two uses of an unknown callable")]
fn external_uses(world: &mut crate::World) {
    let source = "import missing\nclass Derived(Base): pass\nunknown()\nunknown()\n";
    let start = source.find("class").unwrap();
    let end = source.find("\nunknown").unwrap();
    let mut file = file(source, vec![symbol(("derived", "Derived", "file:a.py"), ("class", start, end))]);
    file.imports.push(Import { file_path: "a.py".into(), source: "import missing".into(), line: 1 });
    file.inheritances.push(Inheritance {
        source_key: "derived".into(),
        file_path: "a.py".into(),
        language: "python".into(),
        target_name: "Base".into(),
        line: 2,
        evidence: "class Derived(Base)".into(),
    });
    let start = source.find("unknown()").unwrap();
    let mut reference = call(start, start + 9, "unknown");
    reference.relationship = "REFERENCES".into();
    let later = source.rfind("unknown()").unwrap();
    file.calls = vec![reference, call(later, later + 9, "unknown")];
    world.put(ParsedRepository { files: vec![file] });
}

#[then("resolution emits imports, inheritance, references and calls in order")]
fn edge_order(world: &mut crate::World) {
    let graph = world.get::<ResolvedGraph>();
    assert_eq!(
        graph.connections.iter().map(|e| e.type_.as_str()).collect::<Vec<_>>(),
        ["IMPORTS", "INHERITS", "REFERENCES", "CALLS"]
    );
    assert_eq!(
        graph.external_nodes.iter().map(|n| n.kind.as_str()).collect::<Vec<_>>(),
        ["module", "type", "callable"]
    );
}

#[then("resolution retains import evidence and shares the external callable")]
fn external_evidence(world: &mut crate::World) {
    let graph = world.get::<ResolvedGraph>();
    assert_eq!(graph.connections[2].target_key, graph.connections[3].target_key);
    assert_eq!(graph.connections[2].source_key, "file:a.py");
    assert_eq!(graph.connections[0].confidence, "EXTRACTED");
    assert_eq!(graph.connections[0].evidence.as_deref(), Some("import missing"));
}
#[given("resolution finds caller invoking target in the same file")]
fn internal_call(world: &mut crate::World) {
    let source = "def target(): pass\ndef caller():\n target()\n";
    let caller = source.find("def caller").unwrap();
    let target = symbol(("target", "target", "file:a.py"), ("function", 0, source.find('\n').unwrap()));
    let mut file =
        file(source, vec![target, symbol(("caller", "caller", "file:a.py"), ("function", caller, source.len() - 1))]);
    let start = source.rfind("target()").unwrap();
    file.calls.push(call(start, start + 8, "target"));
    world.put(ParsedRepository { files: vec![file] });
}

#[then("resolution connects caller to target without external nodes")]
fn internal_edge(world: &mut crate::World) {
    let graph = world.get::<ResolvedGraph>();
    assert_eq!(graph.connections[0].source_key, "caller");
    assert_eq!(graph.connections[0].target_key, "target");
    assert!(graph.external_nodes.is_empty());
}
