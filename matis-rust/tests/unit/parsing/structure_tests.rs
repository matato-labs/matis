use super::*;
use crate::{parsing::syntax::parse, syntax::named_children};
use tree_sitter_language_pack::{ProcessConfig, process};

use crate::domain::models::SourceFile;
use cucumber::{given, then, when};
#[given("the Kotlin structure includes declarations, companions and anonymous callbacks")]
fn kotlin(world: &mut crate::World) {
    let source = crate::domain::models::SourceFile {
        path: "sample.kt".into(),
        absolute_path: "sample.kt".into(),
        language: "kotlin".into(),
        source: concat!(
            "package coffee\ninterface Reader {\n fun read(): Int\n}\n",
            "class Child {\n companion object {}\n}\nclass Named {\n companion object Factory {}\n}\n",
            "object Singleton {}\ntypealias Label = String\nfun String.extension(): Int = 1\n",
            "fun <T> generic(value: T): T = value\nval callback = { 1 }\n",
            "val anonymous = fun(): Int { return 1 }\n"
        )
        .as_bytes()
        .to_vec(),
    };

    world.put(source);
}

#[when("the structure parser extracts declarations from syntax alone")]
fn extract(world: &mut crate::World) -> Result<()> {
    let source = world.get::<SourceFile>();
    let tree = parse(&source.language, &source.source)?;
    world.put(extract_structure(&ParsedSyntax { source, root: tree.root_node() }, &[])?);
    Ok(())
}

#[then("the Kotlin structure keeps declaration kinds, companion names and callback signatures")]
fn declarations(world: &mut crate::World) {
    let items = world.get::<Vec<StructureItem>>();
    let names: Vec<_> = items.iter().map(|item| (item.name.as_deref(), kind_name(&item.kind))).collect();
    assert_eq!(
        names,
        [
            (Some("coffee"), "module".into()),
            (Some("Reader"), "interface".into()),
            (Some("Child"), "class".into()),
            (Some("Named"), "class".into()),
            (Some("Singleton"), "class".into()),
            (Some("Label"), "type".into()),
            (Some("extension"), "function".into()),
            (Some("generic"), "function".into()),
            (None, "function".into()),
            (None, "function".into()),
        ]
    );
    for (index, name, kind) in [
        (1, "read", StructureKind::Function),
        (2, "Companion", StructureKind::Class),
        (3, "Factory", StructureKind::Class),
    ] {
        assert_eq!(items[index].children.len(), 1);
        assert_eq!(items[index].children[0].name.as_deref(), Some(name));
        assert_eq!(items[index].children[0].kind, kind);
    }
    assert_eq!(items[8].signature.as_deref(), Some("{ 1 }"));
    assert_eq!(items[9].signature.as_deref(), Some("fun(): Int { return 1 }"));
}

#[given(regex = r"^the Kotlin structure has a native (absent|empty|legacy) name$")]
fn native_name(world: &mut crate::World, name: String) {
    world.put(match name.as_str() {
        "absent" => None,
        "empty" => Some(String::new()),
        _ => Some(name),
    });
}

#[when("the Kotlin structure reconciles the interface and extension with native metadata")]
fn reconcile(world: &mut crate::World) -> Result<()> {
    let name = world.take::<Option<String>>();
    let source = world.get::<SourceFile>();
    let tree = parse("kotlin", &source.source)?;
    let nodes = named_children(tree.root_node());
    let syntax = ParsedSyntax { source, root: tree.root_node() };
    let native = vec![
        StructureItem {
            name: Some("Reader".into()),
            kind: StructureKind::Class,
            span: span(nodes[0]),
            ..Default::default()
        },
        StructureItem {
            name,
            kind: StructureKind::Function,
            span: span(nodes[1]),
            signature: Some("native header".into()),
            visibility: Some("private".into()),
            decorators: vec!["@native".into()],
            doc_comment: Some("native documentation".into()),
            body_span: Some(span(nodes[1])),
            ..Default::default()
        },
    ];
    let original = native.clone();
    let items = extract_structure(&syntax, &native)?;

    world.put((native, original, items));
    Ok(())
}

#[then("the Kotlin structure restores the interface and extension names without mutating native metadata")]
fn reconciled(world: &mut crate::World) {
    let (native, original, items) = world.take::<(Vec<StructureItem>, Vec<StructureItem>, Vec<StructureItem>)>();
    let expected = vec![
        StructureItem {
            kind: StructureKind::Interface,
            signature: Some("@Trace internal interface Reader {}".into()),
            visibility: Some("internal".into()),
            decorators: vec!["@Trace".into()],
            ..native[0].clone()
        },
        StructureItem { name: Some("brew".into()), ..native[1].clone() },
    ];
    assert_eq!(items, expected);
    assert_eq!(native, original);
}

#[when("the Kotlin structure merges a native class with interface syntax")]
fn merge(world: &mut crate::World) -> Result<()> {
    let name = world.take::<Option<String>>();
    let source = world.get::<SourceFile>();
    let tree = parse("kotlin", &source.source)?;
    let node = crate::syntax::walk(tree.root_node()).find(|node| node.kind() == "class_declaration").unwrap();
    let syntax = ParsedSyntax { source, root: tree.root_node() };
    let native = StructureItem {
        name,
        kind: StructureKind::Class,
        span: span(node),
        signature: Some("native header".into()),
        visibility: Some("private".into()),
        decorators: vec!["@native".into()],
        doc_comment: Some("native documentation".into()),
        body_span: Some(span(node)),
        ..Default::default()
    };
    let items = extract_structure(&syntax, std::slice::from_ref(&native))?;

    world.put((native, items));
    Ok(())
}

#[then(regex = r"^the Kotlin structure reports only interfaces with native name (legacy|absent)$")]
fn interface(world: &mut crate::World, expected: String) {
    let (native, items) = world.take::<(StructureItem, Vec<StructureItem>)>();
    let expected_name = (expected == "legacy").then_some("legacy");
    let merged = items.iter().find(|item| item.signature.as_deref() == Some("native header")).unwrap();
    assert_eq!(
        *merged,
        StructureItem { name: expected_name.map(str::to_owned), kind: StructureKind::Interface, ..native }
    );
    assert!(items.iter().all(|item| item.kind == StructureKind::Interface));
}
fn capture<'a>(node: Node<'a>, name: Option<&str>, kind: &str) -> CapturedDeclaration<'a> {
    CapturedDeclaration { node, name: name.map(str::to_owned), kind: kind.to_owned(), has_name: name.is_some() }
}

#[when("the structure parser revises the first class with named and unnamed captures")]
fn revise(world: &mut crate::World) -> Result<()> {
    let source = world.get::<SourceFile>().source.as_slice();
    let tree = parse("java", source)?;
    let nodes = named_children(tree.root_node());
    let extraction = Extraction { source, adapter: get_adapter("java")? };
    let mut captures = CapturedDeclarations::default();
    extraction.add_capture(&mut captures, capture(nodes[0], None, "class"));
    extraction.add_capture(&mut captures, capture(nodes[1], Some("Second"), "class"));
    let signature_pointer = captures.entries[0].1.signature.as_ref().unwrap().as_ptr();
    extraction.add_capture(&mut captures, capture(nodes[0], Some("Named"), "function"));
    extraction.add_capture(&mut captures, capture(nodes[0], Some("Last"), "interface"));
    extraction.add_capture(&mut captures, capture(nodes[0], None, "class"));

    let first = captures.entries[0].1.clone();
    let stable = captures.entries[0].1.signature.as_ref().unwrap().as_ptr() == signature_pointer;
    let positions = (captures.entries.len(), captures.positions[&nodes[0].id()], captures.entries[1].0 == nodes[1]);
    extraction.add_capture(&mut captures, capture(nodes[0], Some(""), "method"));
    let last = captures.entries[0].1.clone();
    world.put((first, last, stable, positions));
    Ok(())
}

#[then("the structure parser keeps the first position and signature but takes the last explicit name and kind")]
fn revised(world: &mut crate::World) {
    let (first, last, stable, positions) = world.take::<(StructureItem, StructureItem, bool, (usize, usize, bool))>();
    assert_eq!(positions, (2, 0, true));
    assert!(stable);
    assert_eq!(first.name.as_deref(), Some("Last"));
    assert_eq!(first.kind, StructureKind::Interface);
    assert_eq!(first.visibility.as_deref(), Some("public"));
    assert_eq!(first.decorators, ["@Trace"]);

    assert_eq!(last.name.as_deref(), Some(""));
    assert_eq!(last.kind, StructureKind::Method);
}

#[given(regex = r"^the structure parser receives (\d+) JavaScript functions$")]
fn many(world: &mut crate::World, count: usize) {
    world.put((0..count).map(|index| format!("function f{index}() {{}}\n")).collect::<String>());
}

#[when("the structure parser collects JavaScript declarations")]
fn collect(world: &mut crate::World) -> Result<()> {
    let source = world.get::<String>();
    let tree = parse("javascript", source.as_bytes())?;
    let extraction = Extraction { source: source.as_bytes(), adapter: get_adapter("javascript")? };
    let query = declaration_query("javascript")?.unwrap();
    let declarations = extraction.captured_declarations(tree.root_node(), &query);

    world.put(declarations.into_iter().map(|(node, item)| (node.start_byte(), item.name)).collect::<Vec<_>>());
    Ok(())
}

#[then("the structure parser keeps 5000 declarations from f0 to f4999 in strict source order")]
fn ordered(world: &mut crate::World) {
    let declarations = world.get::<Vec<(usize, Option<String>)>>();
    assert_eq!(declarations.len(), 5000);
    assert_eq!(declarations[0].1.as_deref(), Some("f0"));
    assert_eq!(declarations[4999].1.as_deref(), Some("f4999"));
    assert!(declarations.windows(2).all(|pair| pair[0].0 < pair[1].0));
}

#[when("the structure parser flattens nested Python declarations")]
fn flatten(world: &mut crate::World) -> Result<()> {
    let source = world.get::<SourceFile>().source.as_slice();
    let tree = parse("python", source)?;
    let native = process(std::str::from_utf8(source)?, &ProcessConfig::new("python"))?;
    let original = native.structure.clone();
    let mut declarations = vec![];
    native_declarations(tree.root_node(), &native.structure, &mut declarations);

    let shallow = without_children(&native.structure[0]);
    world.put((
        native.structure,
        original,
        shallow,
        declarations.into_iter().map(|(_, item)| item).collect::<Vec<_>>(),
    ));
    Ok(())
}

#[then("the structure parser copies metadata but not descendants and leaves the original tree intact")]
fn shallow(world: &mut crate::World) {
    let (native, original, shallow, declarations) =
        world.take::<(Vec<StructureItem>, Vec<StructureItem>, StructureItem, Vec<StructureItem>)>();
    assert_eq!(declarations.len(), 3);
    assert!(declarations.iter().all(|item| item.children.is_empty()));
    assert_eq!(native, original);
    let first = &native[0];

    assert_eq!(shallow.name, first.name);
    assert_eq!(shallow.kind, first.kind);
    assert_eq!(shallow.span, first.span);
    assert_eq!(shallow.signature, first.signature);
    assert_eq!(shallow.body_span, first.body_span);
    assert_eq!(shallow.doc_comment, first.doc_comment);
    assert_eq!(shallow.decorators, first.decorators);
    assert_eq!(shallow.visibility, first.visibility);
}

#[when("the structure parser normalizes an unchanged Java declaration")]
fn normalize_java(world: &mut crate::World) -> Result<()> {
    let source = world.get::<SourceFile>().source.as_slice();
    let tree = parse("java", source)?;
    let node = tree.root_node().named_child(0).unwrap();
    let extraction = Extraction { source, adapter: get_adapter("java")? };
    let native = StructureItem {
        name: Some("old".to_owned()),
        kind: StructureKind::Class,
        span: span(node),
        signature: Some("native header".to_owned()),
        visibility: Some("private".to_owned()),
        decorators: vec!["@native".to_owned()],
        doc_comment: Some("native documentation".to_owned()),
        body_span: Some(span(node)),
        ..Default::default()
    };
    let pointer = native.signature.as_ref().unwrap().as_ptr();
    let (_, result) = extraction.canonical_declaration(node, native).unwrap();

    let stable = result.signature.as_ref().unwrap().as_ptr() == pointer;
    world.put((result, stable, span(node)));
    Ok(())
}

#[then("the structure parser corrects the name without rebuilding native metadata")]
fn retained(world: &mut crate::World) {
    let (result, stable, original) = world.take::<(StructureItem, bool, tree_sitter_language_pack::Span)>();
    assert_eq!(result.name.as_deref(), Some("Declared"));
    assert_eq!(result.signature.as_deref(), Some("native header"));
    assert!(stable);
    assert_eq!(result.visibility.as_deref(), Some("private"));
    assert_eq!(result.decorators, ["@native"]);
    assert_eq!(result.doc_comment.as_deref(), Some("native documentation"));
    assert_eq!(result.body_span, Some(original));
}

#[when("the structure parser unwraps a decorated Python definition")]
fn unwrap_definition(world: &mut crate::World) -> Result<()> {
    let source = world.get::<SourceFile>().source.as_slice();
    let tree = parse("python", source)?;
    let wrapper = tree.root_node().named_child(0).unwrap();
    let definition = wrapper.child_by_field_name("definition").unwrap();
    let native = StructureItem { span: span(wrapper), signature: Some("old".to_owned()), ..Default::default() };
    let extraction = Extraction { source, adapter: get_adapter("python")? };
    let (node, item) = extraction.canonical_declaration(wrapper, native).unwrap();

    world.put((node == definition, item, span(definition)));
    Ok(())
}

#[then("the structure parser rebuilds the signature and span while retaining the decorator")]
fn rebuilt(world: &mut crate::World) {
    let (same, item, definition) = world.take::<(bool, StructureItem, tree_sitter_language_pack::Span)>();
    assert!(same);
    assert_eq!(item.span, definition);
    assert_eq!(item.signature.as_deref(), Some("def run():\n pass"));
    assert_eq!(item.decorators, ["@decorate"]);
}
