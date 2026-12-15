use crate::domain::models::{ParsedFile, SourceFile};
use crate::parsing::{
    adapters::get_adapter,
    queries,
    syntax::{DeclarationHeader, inheritance_names, modifier_metadata, parse},
};
use anyhow::Result;
use cucumber::{given, then, when};
#[then("the java adapter preserves the public constructor, package, supertypes and method reference")]
fn java_constructors_references_and_native_headers(world: &mut crate::World) {
    let file = world.get::<ParsedFile>();
    let constructor = file.symbols.iter().find(|s| s.kind == "constructor").unwrap();
    assert_eq!(constructor.name, "Child");
    assert_eq!(constructor.signature.as_deref(), Some("public Child() {}"));
    assert_eq!(constructor.visibility.as_deref(), Some("public"));
    assert_eq!(file.inheritances.iter().map(|i| i.target_name.as_str()).collect::<Vec<_>>(), ["Base", "Reader"]);
    assert!(file.calls.iter().any(|call| call.name == "run" && call.relationship == "REFERENCES"));
    assert!(file.symbols.iter().any(|symbol| symbol.name == "coffee" && symbol.kind == "module"));
}

#[then("the typescript adapter keeps callable interface properties and the handler but omits data properties")]
fn typescript_keeps_only_callable_interface_properties(world: &mut crate::World) {
    let file = world.get::<ParsedFile>();
    let names: Vec<_> = file.symbols.iter().map(|symbol| symbol.name.as_str()).collect();
    assert!(names.contains(&"read"));
    assert!(names.contains(&"nested"));
    assert!(names.contains(&"handler"));
    assert!(!names.contains(&"name"));
}

#[then("the kotlin adapter records the companion, interface, method, import and base types")]
fn kotlin_companions_interfaces_imports_and_base_types(world: &mut crate::World) {
    let file = world.get::<ParsedFile>();
    assert!(file.symbols.iter().any(|symbol| symbol.name == "Companion"));
    assert!(file.symbols.iter().any(|symbol| symbol.name == "Reader" && symbol.kind == "interface"));
    assert!(file.symbols.iter().any(|symbol| symbol.name == "read"));
    assert!(file.imports.iter().any(|import| import.source == "import coffee.Base"));
    assert_eq!(file.inheritances.iter().map(|i| i.target_name.as_str()).collect::<Vec<_>>(), ["Base", "Reader"]);
}

#[then("the go adapter names both functions by assignment position and preserves call order")]
fn go_literals_use_parallel_assignment_positions(world: &mut crate::World) {
    let file = world.get::<ParsedFile>();
    assert!(file.symbols.iter().any(|symbol| symbol.name == "first" && symbol.kind == "function"));
    assert!(file.symbols.iter().any(|symbol| symbol.name == "second" && symbol.kind == "function"));
    assert_eq!(
        file.calls.iter().map(|call| call.name.as_str()).collect::<Vec<_>>(),
        ["work", "brew", "first", "second"]
    );
}

#[then("the elixir adapter excludes declaration heads and retains the serialized macro kind")]
fn elixir_form_heads_are_not_calls_and_macro_kind_keeps_wire_text(world: &mut crate::World) {
    let file = world.get::<ParsedFile>();
    assert_eq!(file.calls.iter().map(|call| call.name.as_str()).collect::<Vec<_>>(), ["is_binary", "prepare", "serve"]);
    assert_eq!(file.symbols.iter().find(|symbol| symbol.name == "wrap").unwrap().kind, "{\"other\":\"macro\"}");
}

#[then("the rust adapter imports only external modules and tracks local shadowing in macro arguments")]
fn rust_external_modules_and_opaque_shadowed_targets(world: &mut crate::World) {
    let file = world.get::<ParsedFile>();
    assert!(file.imports.iter().any(|import| import.source == "mod child;"));
    assert!(!file.imports.iter().any(|import| import.source.starts_with("mod inline")));
    assert!(!file.calls.iter().find(|call| call.name == "helper").unwrap().bare_target);
    assert!(file.calls.iter().any(|call| call.name == "nested!"));
}

#[then("the python adapter retains decorator text on each definition and excludes the metaclass")]
fn python_decorators_keep_exact_text_names_and_definition_boundaries(world: &mut crate::World) {
    let file = world.get::<ParsedFile>();
    let outer = file.symbols.iter().find(|symbol| symbol.name == "Outer").unwrap();
    assert_eq!(outer.decorators, ["@trace(\"café\")", "@pkg.decorator(\n    flag=True,\n)"]);
    let run = file.symbols.iter().find(|symbol| symbol.name == "run").unwrap();
    assert_eq!(run.decorators, ["@staticmethod", "@audit"]);
    let nested = file.symbols.iter().find(|symbol| symbol.name == "nested").unwrap();
    assert_eq!(nested.decorators, ["@inner"]);
    assert_eq!(
        file.inheritances.iter().map(|base| base.target_name.as_str()).collect::<Vec<_>>(),
        ["pkg.Base", "Other"]
    );
}

#[when("the language adapter reads the outer class modifiers")]
fn modifiers(world: &mut crate::World) -> Result<()> {
    let input = world.get::<SourceFile>();
    let language = &input.language;
    let source = &input.source;
    let tree = parse(language, source)?;
    let node = crate::syntax::walk(tree.root_node()).find(|node| node.kind() == "class_declaration").unwrap();
    let direct = modifier_metadata((node, source), &["public", "private", "protected", "internal"], None);
    let query = modifier_metadata((node, source), &[], queries::metadata(language));
    let adapter = get_adapter(language)?.metadata(node, source);
    world.put([direct, query, adapter]);
    Ok(())
}
type Metadata = (Option<String>, Vec<String>);
#[then(regex = r"^the language adapter reports only (\w+) and (.+)$")]
fn metadata(world: &mut crate::World, visibility: String, annotation: String) {
    let [direct, query, adapter] = world.get::<[Metadata; 3]>();
    let expected = (Some(visibility.clone()), vec![annotation.clone()]);
    assert_eq!(direct, &expected);
    assert_eq!(adapter, &expected);
    assert_eq!(query, &((world.get::<SourceFile>().language == "kotlin").then_some(visibility), vec![annotation]));
}

#[given(regex = r"^the (\w+) adapter is reading a (class|interface)$")]
fn declaration(world: &mut crate::World, language: String, kind: String) {
    world.put((language, kind));
}

#[given(regex = r"^the declaration header is ((?s:.+))$")]
fn header(world: &mut crate::World, signature: String) {
    let (language, kind) = world.take::<(String, String)>();
    world.put((language, kind, signature.replace("\\n", "\n")));
}

#[when("the language adapter resolves inheritance with and without queries")]
fn inheritance(world: &mut crate::World) -> Result<()> {
    let (language, kind, signature) = world.get::<(String, String, String)>();
    let adapter = get_adapter(language)?;
    let header = || DeclarationHeader { language, kind, signature };
    let mut legacy = adapter.inheritance_policy();
    legacy.query = None;
    world.put([adapter.inheritance(header()), inheritance_names(header(), legacy)]);
    Ok(())
}

#[then(regex = r"^both adapter policies return bases (.+)$")]
fn bases(world: &mut crate::World, expected: String) {
    let expected = expected.split_whitespace().filter(|s| *s != "none").collect::<Vec<_>>();
    for actual in world.get::<[Vec<String>; 2]>() {
        assert_eq!(actual, &expected);
    }
}

#[when("the Rust adapter supplements native imports on lines 2 and 9")]
fn imports(world: &mut crate::World) -> Result<()> {
    let source = &world.get::<SourceFile>().source;
    let tree = parse("rust", source)?;
    let native = vec![("native".to_owned(), 9), (" mod child; ".to_owned(), 2)];
    world.put(get_adapter("rust")?.imports(tree.root_node(), source, native));
    Ok(())
}

#[then("the Rust adapter preserves native whitespace and deduplicates only on the same line")]
fn deduplicated(world: &mut crate::World) {
    assert_eq!(
        world.get::<Vec<(String, usize)>>().as_slice(),
        [(" mod child; ".to_owned(), 2), ("mod child;".to_owned(), 3), ("native".to_owned(), 9)]
    );
}
