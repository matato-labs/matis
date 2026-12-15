use super::*;
use crate::domain::models::{Call, ParsedFile, ParsedRepository, SourceFile};
use crate::metrics::adapters::get_resolution_adapter;
use crate::metrics::receiver_syntax::{self, ReceiverBinding};
use crate::syntax::{named_children, walk};

fn parsed(language: &str, source: &str) -> ParsedFile {
    ParsedFile {
        source: SourceFile {
            path: format!("test.{language}"),
            absolute_path: format!("/test.{language}").into(),
            language: language.to_owned(),
            source: source.as_bytes().to_vec(),
        },
        content_hash: String::new(),
        parse_error: None,
        symbols: vec![],
        imports: vec![],
        calls: vec![],
        inheritances: vec![],
    }
}

fn syntax(language: &str, source: &str) -> Syntax {
    Syntax::new(&parsed(language, source), get_resolution_adapter(language))
}

fn bindings(syntax: &Syntax) -> Vec<ReceiverBinding<'_>> {
    syntax.nodes().into_iter().flat_map(|n| syntax.adapter.receiver_bindings(syntax, n)).collect()
}

fn resolver(language: &str, source: &str) -> CallResolver {
    let file = crate::parsing::parser::parse_file(parsed(language, source).source).unwrap();
    CallResolver::new(&ParsedRepository { files: vec![file] })
}

fn call(resolver: &CallResolver, evidence: &str) -> Call {
    let syntax = resolver.syntax.values().next().unwrap();
    let start = String::from_utf8_lossy(&syntax.source).find(evidence).unwrap();
    let node = syntax.node(start, start + evidence.len()).unwrap_or_else(|| panic!("No call node: {evidence}"));
    Call {
        file_path: syntax.file.source.path.clone(),
        name: String::new(),
        start_byte: start,
        end_byte: node.end_byte(),
        line: node.start_position().row + 1,
        evidence: evidence.to_owned(),
        bare_target: false,
        qualifier: None,
        relationship: "CALLS".to_owned(),
    }
}

fn inferred(resolver: &CallResolver, evidence: &str, lookup: (&str, &str)) -> Option<Vec<String>> {
    let (qualifier, name) = lookup;
    let call = call(resolver, evidence);
    let request = ResolutionRequest {
        file: &resolver.files[&call.file_path],
        call: &call,
        owner: resolver.owner(&call),
        name: name.to_owned(),
        qualifier: Some(qualifier.to_owned()),
    };
    ReceiverTypes::infer(resolver, &request).map(|types| types.into_iter().map(|s| s.name).collect())
}

use cucumber::{gherkin::Step, given, then, when};

#[given(regex = r"^receiver analysis reads (\w+) source$")]
fn source_code(world: &mut crate::World, language: String, step: &Step) {
    world.put((language, format!("{}\n", step.docstring.as_ref().unwrap().trim())));
}

#[given(regex = r"^receiver analysis reads Python type (\S+)$")]
fn python_type(world: &mut crate::World, name: String) {
    world.put(("python".to_owned(), name));
}

#[given("receiver analysis reads 500 TypeScript functions with an input parameter")]
fn repeated_input(world: &mut crate::World) {
    let source =
        (0..500).map(|index| format!("function f{index}(input: Thing) {{ input.run(); }}\n")).collect::<String>();

    world.put(("typescript".to_owned(), source));
}

#[when("receiver analysis parses source")]
fn parse(world: &mut crate::World) {
    let (language, source) = world.get::<(String, String)>();
    world.put(syntax(language, source));
}

#[when("receiver analysis indexes bindings")]
fn index_bindings(world: &mut crate::World) {
    parse(world);
    let original = world.get::<Syntax>();
    let map = [(original.file.source.path.clone(), original.clone())].into();
    world.put(ReceiverTypes::new(&map));
}

#[then("receiver lookup on a clone with no adapter preserves every declaration and scope")]
fn cached_bindings(world: &mut crate::World) {
    let original = world.get::<Syntax>();
    let index = world.get::<ReceiverTypes>();
    let mut cloned = original.clone();
    // A different extraction policy must not change the already cached declarations.
    cloned.adapter = get_resolution_adapter("unknown");
    let expected = bindings(original);
    let restored = index.bindings_for(&cloned);
    assert_eq!(expected.len(), restored.len());
    for (left, right) in expected.iter().zip(&restored) {
        assert_eq!(left.name, right.name);
        assert_eq!(left.annotation, right.annotation);
        assert_eq!(left.node.kind(), right.node.kind());
        assert_eq!(left.node.byte_range(), right.node.byte_range());
        assert_eq!(left.scope.kind(), right.scope.kind());
        assert_eq!(left.scope.byte_range(), right.scope.byte_range());
        assert_eq!((left.inferred, left.member, left.static_), (right.inferred, right.member, right.static_));
    }
}

#[then("receiver lookup at the last call matches the full index and excludes missing or out-of-scope bindings")]
fn scoped_lookup(world: &mut crate::World) {
    let (_, source) = world.get::<(String, String)>();
    let syntax = world.get::<Syntax>();
    let index = world.get::<ReceiverTypes>();
    let all = index.bindings_for(syntax);
    let position = source.rfind("input.run").unwrap();
    let expected: Vec<_> = all
        .iter()
        .filter(|binding| {
            binding.name == "input" && binding.scope.start_byte() <= position && position < binding.scope.end_byte()
        })
        .collect();
    let selected = index.bindings_at(syntax, "input", position);
    assert_eq!(selected.len(), 1);
    assert_eq!(expected.len(), selected.len());
    assert_eq!(selected[0].annotation, expected[0].annotation);
    assert_eq!(selected[0].scope, expected[0].scope);
    assert_eq!(selected[0].node, expected[0].node);
    assert!(index.bindings_at(syntax, "input", source.len()).is_empty());
    assert!(index.bindings_at(syntax, "missing", position).is_empty());
}

#[then("receiver types retain the qualified generic name but reject tuples, mutable references and missing types")]
fn rust_types(world: &mut crate::World) {
    let syntax = world.get::<Syntax>();
    let parameters: Vec<_> = syntax.nodes().into_iter().filter(|n| n.kind() == "parameter").collect();
    let names: Vec<_> =
        parameters.into_iter().map(|n| receiver_syntax::type_name(field(n, &["type"]), &syntax.source)).collect();
    assert_eq!(names, vec![Some("pkg::Thing".into()), None, None]);
    assert_eq!(receiver_syntax::type_name(None, &syntax.source), None);
}

#[then(regex = r"^receiver type name is (\S+)$")]
fn unicode_type(world: &mut crate::World, expected: String) {
    let syntax = world.get::<Syntax>();
    let root = syntax.root().unwrap();
    let node = walk(root).find(|n| n.start_byte() == 0 && n.end_byte() == syntax.source.len()).unwrap();
    assert_eq!(receiver_syntax::type_name(Some(node), &syntax.source), (expected != "unknown").then_some(expected));
}

struct BindingFacts {
    name: String,
    annotation: Option<String>,
    member: bool,
    inferred: bool,
    static_: bool,
}

#[when("receiver analysis collects bindings")]
fn collect(world: &mut crate::World) {
    parse(world);
    let facts = bindings(world.get::<Syntax>())
        .into_iter()
        .map(|b| BindingFacts {
            name: b.name,
            annotation: b.annotation,
            member: b.member,
            inferred: b.inferred,
            static_: b.static_,
        })
        .collect::<Vec<_>>();
    world.put(facts);
}

#[then("receiver bindings satisfy")]
fn binding_properties(world: &mut crate::World, step: &Step) {
    let facts = world.get::<Vec<BindingFacts>>();
    for row in step.table.as_ref().unwrap().rows.iter().skip(1) {
        let entry = facts.iter().find(|f| f.name == row[0]);
        if row[1] == "absent" {
            assert!(entry.is_none(), "Unexpected binding {}", row[0]);
            continue;
        }
        let fact = entry.unwrap_or_else(|| panic!("Missing binding {}", row[0]));
        assert_property(fact, &row[1]);
    }
}

fn assert_property(fact: &BindingFacts, property: &str) {
    match property {
        "static" => assert!(fact.static_),
        "member" => assert!(fact.member),
        "nonmember" => assert!(!fact.member),
        "inferred" => assert!(fact.inferred),
        "unknown" => assert!(fact.annotation.is_none()),
        name => assert_eq!(fact.annotation.as_deref(), Some(name)),
    }
}

#[then("receiver writes include a.b without its components and both unpacked names with the whole pattern")]
fn assignment_names(world: &mut crate::World) {
    let syntax = world.get::<Syntax>();
    let assignments: Vec<_> = syntax.nodes().into_iter().filter(|n| n.kind() == "assignment").collect();
    assert_eq!(ReceiverInference::write_names(syntax, assignments[0]), ["a.b".to_owned()].into());
    let writes = ReceiverInference::write_names(syntax, assignments[1]);
    assert!(writes.contains("x") && writes.contains("y") && writes.contains("x,y"));
    assert_eq!(named_children(assignments[0])[0].kind(), "attribute");
}

fn path_written_for(resolver: &CallResolver, evidence: &str, receiver: bool) -> bool {
    let call = call(resolver, evidence);
    let request = ResolutionRequest {
        file: &resolver.files[&call.file_path],
        call: &call,
        owner: resolver.owner(&call),
        name: "run".into(),
        qualifier: Some("x".into()),
    };
    ReceiverInference::new(resolver).path_written(&request, receiver)
}

#[given(regex = r"^receiver analysis initializes Python x annotated Thing with (\S+)$")]
fn initialized(world: &mut crate::World, value: String) {
    let source =
        format!("class Thing:\n def run(self): pass\nclass Other: pass\ndef f():\n x: Thing = {value}\n x.run()\n");
    world.put(("python".to_owned(), source));
}

fn typed_function(world: &mut crate::World, body: String) {
    let body = body.replace("; ", "\n ");
    let source = format!("class Thing:\n def run(self): pass\ndef f(x: Thing):\n {body}\n");
    world.put(("python".to_owned(), source));
}

#[given(regex = r"^receiver analysis sees Python aliases (.+) with member write (\S+)$")]
fn alias_writes(world: &mut crate::World, aliases: String, write: String) {
    let assignment = if write == "none" { String::new() } else { format!("{write}.run = other") };
    typed_function(world, format!("{aliases}\n {assignment}\n x.run()"));
}

#[given(regex = r"^receiver analysis sees a Python call on typed x followed by (.+)$")]
fn later_writes(world: &mut crate::World, statement: String) {
    typed_function(world, format!("x.run()\n {statement}"));
}

#[when(regex = r"^receiver analysis infers the type for (\S+)\.run\(\)$")]
fn infer(world: &mut crate::World, qualifier: String) {
    let (language, source) = world.get::<(String, String)>();
    let resolver = resolver(language, source);
    let result = inferred(&resolver, &format!("{qualifier}.run()"), (&qualifier, "run"));
    world.put(resolver);
    world.put(result);
}

#[then(regex = r"^receiver inference returns (\w+)$")]
fn inference_result(world: &mut crate::World, expected: String) {
    let expected = match expected.as_str() {
        "absent" => None,
        "unsafe" => Some(vec![]),
        _ => Some(vec![expected]),
    };
    assert_eq!(world.get::<Option<Vec<String>>>(), &expected);
}

#[then("receiver resolution finds one run method on x")]
fn member(world: &mut crate::World) {
    let resolver = world.get::<CallResolver>();
    let call = call(resolver, "x.run()");
    let request = ResolutionRequest {
        file: &resolver.files[&call.file_path],
        call: &call,
        owner: resolver.owner(&call),
        name: "run".into(),
        qualifier: Some("x".into()),
    };
    let members = ReceiverTypes::resolve(resolver, &request).unwrap();
    assert_eq!(members.len(), 1);
    assert_eq!(members[0].name, "run");
}

#[then("receiver lookup prefers the declared binding of x over the inferred one")]
fn nearest(world: &mut crate::World) {
    let resolver = world.get::<CallResolver>();
    let inference = ReceiverInference::new(resolver);
    let bindings = inference.bindings(resolver.files.keys().next().unwrap());
    let entries: Vec<_> = bindings.iter().filter(|b| b.name == "x").collect();
    let nearest = ReceiverInference::nearest(entries);
    assert_eq!(nearest.len(), 1);
    assert!(!nearest[0].inferred);
}

#[then(regex = r"^receiver write detection for x is (true|false) and for x\.run is (true|false)$")]
fn written(world: &mut crate::World, receiver: bool, member: bool) {
    let resolver = world.get::<CallResolver>();
    assert_eq!(path_written_for(resolver, "x.run()", false), member);
    assert_eq!(path_written_for(resolver, "x.run()", true), receiver);
}
