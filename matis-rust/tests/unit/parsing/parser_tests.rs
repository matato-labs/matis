//! Test record assembly with native-shaped data, without native processing.
use super::*;
use std::path::PathBuf;
use tree_sitter_language_pack::{Span, StructureKind};

fn source(text: &str) -> SourceFile {
    SourceFile {
        path: "main.py".into(),
        absolute_path: PathBuf::from("/repo/main.py"),
        language: "python".into(),
        source: text.as_bytes().to_vec(),
    }
}

use cucumber::{gherkin::Step, given, then, when};

#[given("the parser has native metadata for Brew with an unnamed method")]
fn native(world: &mut crate::World) {
    let item = StructureItem {
        name: Some("Brew".into()),
        kind: StructureKind::Class,
        span: Span { start_byte: 0, end_byte: 30, start_line: 0, start_column: 1, end_line: 5, end_column: 6 },
        signature: Some("class Brew(Base):".into()),
        visibility: Some("public".into()),
        decorators: vec!["@coffee".into()],
        children: vec![StructureItem {
            name: Some(String::new()),
            kind: StructureKind::Method,
            span: Span { start_byte: 10, end_byte: 20, start_line: 2, start_column: 3, end_line: 4, end_column: 5 },
            ..Default::default()
        }],
        ..Default::default()
    };

    world.put(item);
}

#[when("the parser assembles symbols for main.py")]
fn assemble(world: &mut crate::World) -> Result<()> {
    let item = world.get::<StructureItem>();
    let mut file = ParsedFile {
        source: source(""),
        content_hash: "hash".into(),
        parse_error: None,
        symbols: vec![],
        imports: vec![],
        calls: vec![],
        inheritances: vec![],
    };
    add_structure(&mut file, item, ("file:main.py", &[]))?;

    world.put(file);
    Ok(())
}

#[then("the parser preserves symbol identity, metadata, one-based coordinates and inheritance evidence")]
fn symbols(world: &mut crate::World) {
    let file = world.get::<ParsedFile>();
    let item = world.get::<StructureItem>();
    assert_eq!(file.symbols.len(), 2);
    let outer = &file.symbols[0];
    let inner = &file.symbols[1];
    assert_eq!(outer.key, "symbol:main.py::Brew:0");
    assert_eq!(outer.parent_key, "file:main.py");
    assert_eq!(outer.signature, item.signature);
    assert_eq!(outer.visibility, item.visibility);
    assert_eq!(outer.decorators, item.decorators);
    assert_eq!((outer.start_line, outer.start_column, outer.end_line, outer.end_column), (1, 2, 6, 7));
    assert_eq!(inner.name, "<anonymous>");
    assert_eq!(inner.qualified_name, "main.py::Brew.<anonymous>");
    assert_eq!(inner.key, "symbol:main.py::Brew.<anonymous>:10");
    assert_eq!(inner.parent_key, outer.key);
    assert_eq!((inner.start_byte, inner.end_byte), (10, 20));
    assert_eq!((inner.start_line, inner.start_column, inner.end_line, inner.end_column), (3, 4, 5, 6));
    assert!(inner.complexity.is_none() && inner.line_count.is_none() && inner.parameter_count.is_none());
    assert_eq!(file.inheritances.len(), 1);
    let inheritance = &file.inheritances[0];
    assert_eq!(inheritance.source_key, outer.key);
    assert_eq!(inheritance.file_path, "main.py");
    assert_eq!(inheritance.language, "python");
    assert_eq!(inheritance.target_name, "Base");
    assert_eq!(inheritance.line, 1);
    assert_eq!(inheritance.evidence, "class Brew(Base):");
}

#[given("the parser receives a service call with 301 accented characters")]
fn accented(world: &mut crate::World) {
    let text = format!("\nservice.brew('{}')", "é".repeat(301));

    world.put(source(&text));
}

#[when("the parser extracts call evidence")]
fn extract(world: &mut crate::World) -> Result<()> {
    let source = world.get::<SourceFile>();
    let tree = syntax::parse(&source.language, &source.source)?;
    world.put(extract_calls(source, tree.root_node(), get_adapter(&source.language)?));
    Ok(())
}

#[then("the parser limits evidence to 300 characters but keeps the full byte span and receiver")]
fn evidence(world: &mut crate::World) -> Result<()> {
    let calls = world.get::<Vec<Call>>();
    let text = std::str::from_utf8(&world.get::<SourceFile>().source)?;
    assert_eq!(calls.len(), 1);
    let call = &calls[0];
    assert_eq!(call.name, "brew");
    assert_eq!(call.file_path, "main.py");
    assert_eq!((call.start_byte, call.end_byte, call.line), (1, text.len(), 2));
    assert_eq!(call.evidence, text[1..].chars().take(300).collect::<String>());
    assert_eq!(call.evidence.chars().count(), 300);
    assert!(!call.bare_target);
    assert_eq!(call.qualifier.as_deref(), Some("service"));
    assert_eq!(call.relationship, "CALLS");
    Ok(())
}

#[then("the parser reports exactly these calls in order")]
fn selected(world: &mut crate::World, step: &Step) {
    let calls = world.get::<Vec<Call>>();
    let rows = &step.table().unwrap().rows[1..];
    assert_eq!(calls.len(), rows.len());
    for (call, row) in calls.iter().zip(rows) {
        assert_eq!(call.evidence, row[0]);
        assert_eq!(call.name, row[1]);
        assert_eq!(call.qualifier.as_deref(), (row[2] != "-").then_some(row[2].as_str()));
        assert_eq!(call.bare_target, row[3].parse::<bool>().unwrap());
        assert_eq!(call.relationship, row[4]);
    }
}
fn first_error_full_walk(root: tree_sitter::Node<'_>) -> Option<tree_sitter::Node<'_>> {
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        if node.is_error() || node.is_missing() {
            return Some(node);
        }
        pending.extend(children(node).into_iter().rev());
    }
    None
}

#[given("the parser has nested errors and missing tokens across grammars")]
fn diagnostics(world: &mut crate::World) {
    world.put([
        ("python", "def valid():\n    helper()\n\ndef broken():\n    é = ;\nother = ;\n"),
        ("python", "def brew()\n    pass\n"),
        ("rust", "fn main() { let value = 1 }"),
        ("javascript", "function brew() { helper(); let value = ; }\nother = ;"),
    ]);
}

#[when("the parser locates the first syntax issue in each file")]
fn issues(world: &mut crate::World) -> Result<()> {
    let mut results = vec![];
    for (language, text) in world.take::<[(&str, &str); 4]>() {
        let tree = syntax::parse(language, text.as_bytes())?;
        let first = first_error_full_walk(tree.root_node()).unwrap();
        results.push((syntax_error(tree.root_node()), first.start_position(), first.is_missing()));
    }
    world.put(results);
    Ok(())
}

#[then("each parser diagnostic matches a complete tree walk including missing tokens")]
fn compare(world: &mut crate::World) {
    let results = world.get::<Vec<(Option<String>, tree_sitter::Point, bool)>>();
    assert!(results.iter().any(|r| r.2));
    for (actual, point, _) in results {
        assert_eq!(
            *actual,
            Some(format!(
                "Syntax error at line {}, column {}; analysis may be incomplete.",
                point.row + 1,
                point.column + 1
            ))
        );
    }
}

#[given("the parser receives 10000 valid statements before an error")]
fn late(world: &mut crate::World) {
    let text = format!("{}broken = ;\n", "value = helper()\n".repeat(10_000));

    world.put(source(&text));
}

#[when("the parser checks syntax")]
fn diagnose(world: &mut crate::World) -> Result<()> {
    let file = world.get::<SourceFile>();
    let tree = syntax::parse(&file.language, &file.source)?;
    world.put(syntax_error(tree.root_node()));
    world.put(tree);
    Ok(())
}

#[then(regex = r"^the parser reports the first error at line (\d+) byte column (\d+)$")]
fn coordinates(world: &mut crate::World, line: usize, column: usize) {
    assert_eq!(
        *world.get::<Option<String>>(),
        Some(format!("Syntax error at line {line}, column {column}; analysis may be incomplete."))
    );
}

#[then("the parser reports no syntax issues")]
fn valid(world: &mut crate::World) {
    assert!(world.get::<Option<String>>().is_none());
}

#[then("the parser times 100 repeated diagnostics")]
fn timing(world: &mut crate::World) {
    let tree = world.get::<tree_sitter::Tree>();
    let start = std::time::Instant::now();
    for _ in 0..100 {
        std::hint::black_box(syntax_error(std::hint::black_box(tree.root_node())));
    }
    eprintln!("100 diagnostics after 10,000 valid statements: {:?}", start.elapsed());
}
