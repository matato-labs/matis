use super::*;
use crate::{
    domain::models::{ParsedRepository, SourceFile},
    metrics::adapters::adapter_for_language,
    parsing::parser::parse_file,
    syntax::walk,
};
use std::path::PathBuf;

fn file(path: &str, source: &str) -> ParsedFile {
    parse_file(SourceFile {
        path: path.into(),
        absolute_path: PathBuf::from("/matis-module-tests").join(path),
        language: "rust".into(),
        source: source.as_bytes().to_vec(),
    })
    .unwrap()
}
fn modules(files: Vec<ParsedFile>) -> RustModules {
    let syntax = files.iter().map(|f| (f.source.path.clone(), Syntax::new(f, adapter_for_language("rust")))).collect();
    RustModules::new(&ParsedRepository { files }, &syntax)
}
use cucumber::{given, then, when};

#[then("the Rust adapter decodes the direct path and ignores conditional attributes")]
fn attributes(world: &mut crate::World) {
    let tree = world.get::<tree_sitter::Tree>();
    let source = world.get::<(String, String)>().1.as_bytes();
    let node = walk(tree.root_node()).find(|n| n.kind() == "mod_item").unwrap();
    assert_eq!(path_attributes(node, source), ["dir/file.rs"]);
}

#[then("the Rust adapter accepts Unicode 16 names and aliases but rejects loose spelling")]
fn escapes(world: &mut crate::World) {
    let tree = world.get::<tree_sitter::Tree>();
    let source = world.get::<(String, String)>().1.as_bytes();
    let modules: Vec<_> = walk(tree.root_node()).filter(|n| n.kind() == "mod_item").collect();
    assert_eq!(path_attributes(modules[0], source), ["☃\u{feff}.rs"]);
    assert!(path_attributes(modules[1], source).is_empty());
    assert_eq!(path_attributes(modules[2], source), ["\u{11f02}.rs"]);
}

#[then("the Rust adapter counts two and zero inputs without self, comments or attributes")]
fn inputs(world: &mut crate::World) {
    let tree = world.get::<tree_sitter::Tree>();
    let source = world.get::<(String, String)>().1.as_bytes();
    let functions: Vec<_> = walk(tree.root_node()).filter(|n| n.kind() == "function_item").collect();
    assert_eq!(parameter_count(functions[0], source), Some(2));
    assert_eq!(parameter_count(functions[1], source), Some(0));
    assert!(has_self_node(functions[0]));
}

#[then("the Rust adapter counts only the guarded wildcard")]
fn guards(world: &mut crate::World) {
    let tree = world.get::<tree_sitter::Tree>();
    let source = world.get::<(String, String)>().1.as_bytes();
    let decisions: Vec<_> =
        walk(tree.root_node()).filter(|n| n.kind() == "match_arm").map(|n| match_decision(n, source)).collect();
    assert_eq!(decisions, [true, false]);
}

#[when("the adapter determines the Rust import path")]
fn path(world: &mut crate::World) {
    let input = world.get::<String>();
    world.put(import_path(input));
}

#[when("the Rust adapter indexes the modules")]
fn build_index(world: &mut crate::World) {
    let files = world.take::<Vec<ParsedFile>>();
    world.put(modules(files));
}

#[given("the Rust adapter has nested inline modules")]
fn inline_files(world: &mut crate::World) {
    let root = file("lib.rs", "mod outer { pub fn local() {} mod inner { pub fn nested() {} } } pub fn top() {}");
    world.put(vec![root.clone()]);
    world.put(root);
}

#[then("the Rust adapter finds that super resolves only inside the child and exposes just the parent declarations")]
fn inline(world: &mut crate::World) {
    let root = world.take::<ParsedFile>();
    let index = world.get::<RustModules>();
    assert!(index.rust_import(&root, "crate::outer", None).is_empty());
    assert_eq!(
        index.rust_symbols(&root, "crate::outer", None).iter().map(|s| s.name.as_str()).collect::<Vec<_>>(),
        ["local", "inner"]
    );
    let position = String::from_utf8_lossy(&root.source.source).find("nested").unwrap();
    assert_eq!(
        index.rust_symbols(&root, "super", Some(position)).iter().map(|s| s.name.as_str()).collect::<Vec<_>>(),
        ["local", "inner"]
    );
    assert!(index.rust_key(&root, "super", None).is_none());
    assert!(index.rust_key(&root, "crate::outer", None).unwrap().contains("outer"));
}

#[given("the Rust adapter has path overrides for external and inline modules with a cycle")]
fn attributes_index_files(world: &mut crate::World) {
    let root = file(
        "lib.rs",
        "#[path = r#\"alternate/feature.rs\"#] mod feature; #[path = \"custom\"] mod inline { mod child; }",
    );
    let feature = file("alternate/feature.rs", "#[path = \"../lib.rs\"] mod cycle; pub fn run() {}");
    let child = file("custom/child.rs", "pub fn work() {}");
    world.put(vec![root.clone(), feature, child]);
    world.put(root);
}

#[then("the Rust adapter finds that the custom files resolve without following the cycle")]
fn attributes_index(world: &mut crate::World) {
    let root = world.take::<ParsedFile>();
    let index = world.get::<RustModules>();
    assert_eq!(index.rust_import(&root, "feature", None)[0].source.path, "alternate/feature.rs");
    assert_eq!(index.rust_files("crate::inline::child")[0].source.path, "custom/child.rs");
    assert!(index.rust_files("crate::feature::cycle").is_empty());
}

#[given("the Rust adapter has two mounts for one module")]
fn ambiguous_files(world: &mut crate::World) {
    let root = file("lib.rs", "#[path = \"shared.rs\"] mod a; #[path = \"shared.rs\"] mod b;");
    let shared = file("shared.rs", "mod child;");
    let child = file("shared/child.rs", "pub fn work() {}");
    world.put(vec![root.clone(), shared.clone(), child]);
    world.put((root, shared));
}

#[then("the Rust adapter finds that only the fully qualified child has a unique key")]
fn ambiguous(world: &mut crate::World) {
    let (root, shared) = world.take::<(ParsedFile, ParsedFile)>();
    let index = world.get::<RustModules>();
    assert!(index.rust_key(&shared, "child", None).is_none());
    assert!(index.rust_key(&root, "crate::a::child", None).is_some());
}

#[given("the Rust adapter has a module tree without standard entry files")]
fn owner_files(world: &mut crate::World) {
    let root = file("owner.rs", "mod child;");
    let child = file("child.rs", "mod leaf;");
    let leaf = file("child/leaf.rs", "fn work() {}");
    world.put(vec![root.clone(), child, leaf]);
    world.put(root);
}

#[then("the Rust adapter finds that the unreferenced owner becomes the root and exposes its leaf")]
fn owner(world: &mut crate::World) {
    let root = world.take::<ParsedFile>();
    let index = world.get::<RustModules>();
    assert_eq!(index.rust_files("crate")[0].source.path, root.source.path);
    assert_eq!(index.rust_files("crate::child::leaf").len(), 1);
}

#[given("the Rust adapter has an inline module with three coincident scope registrations")]
fn equal_files(world: &mut crate::World) {
    let root = file("lib.rs", "mod original { pub fn f() {} }");
    world.put(vec![root.clone()]);
    world.put(root);
}

#[then("the Rust adapter finds that equal spans retain insertion order and duplicate identities are ambiguous")]
fn equal(world: &mut crate::World) {
    use super::super::module_index::ModuleIndex;
    let root = world.take::<ParsedFile>();
    let modules = world.get::<RustModules>();
    let original = &modules.index.scopes["crate::original"][0];
    let mut first = original.as_ref().clone();
    first.identity = "first".into();
    let mut second = original.as_ref().clone();
    second.identity = "second".into();
    let mut index = ModuleIndex::new();
    index.add_scopes([first.clone(), second, first]);
    let position = String::from_utf8_lossy(&root.source.source).find("pub fn").unwrap();
    let scopes = index.scopes_at(&root, Some(position), &modules.syntax);
    assert_eq!(scopes.iter().map(|scope| scope.identity.as_str()).collect::<Vec<_>>(), ["first", "second", "first"]);
    assert!(index.unique_scope(&["first".into()]).is_none());
    assert!(index.unique_scope(&["second".into()]).is_some());
}

#[given("the Rust adapter has competing library and binary roots")]
fn roots(world: &mut crate::World) {
    let root = file("lib.rs", "#[path = \"shared.rs\"] mod a; #[path = \"shared.rs\"] mod b;");
    world.put(vec![root.clone(), file("main.rs", "fn main() {}")]);
    world.put(root);
}

#[then("the Rust adapter cannot choose a crate key")]
fn no_key(world: &mut crate::World) {
    assert!(world.get::<RustModules>().rust_key(world.get::<ParsedFile>(), "crate", None).is_none());
}

#[given("the Rust adapter has no files")]
fn empty(world: &mut crate::World) {
    world.put(Vec::<ParsedFile>::new());
}

#[then("the Rust adapter has no crate files")]
fn no_files(world: &mut crate::World) {
    assert!(world.get::<RustModules>().rust_files("crate").is_empty());
}

#[when("the Rust adapter resolves calls")]
fn resolve(world: &mut crate::World) {
    world.put(CallResolver::new(world.get::<ParsedRepository>()));
}

#[given("the Rust adapter has an inherent implementation of an imported type")]
fn inherent_files(world: &mut crate::World) {
    let root =
        file("lib.rs", "mod types; use crate::types::A; impl A { pub fn run(&self) {} } fn f(a: A) { a.run(); }");
    let types = file("types.rs", "pub struct A;");
    world.put(ParsedRepository { files: vec![root, types] });
}

#[then("the Rust adapter finds exactly one instance method named run")]
fn inherent(world: &mut crate::World) {
    let resolver = world.get::<CallResolver>();
    let parent = resolver.symbols.values().find(|s| s.kind == "struct" && s.name == "A").unwrap();
    let matches = instance_members(resolver, parent, "run");
    assert_eq!(matches.len(), 1);
    let syntax = &resolver.syntax[&matches[0].file_path];
    assert_eq!(static_symbol(syntax, &matches[0]), Some(false));
}

#[given("the Rust adapter has 500 inline modules in one file")]
fn sharing_files(world: &mut crate::World) {
    let source = (0..500).map(|index| format!("mod m{index} {{ pub fn f() {{}} }}")).collect::<Vec<_>>().join("\n");
    let root = file("lib.rs", &source);
    world.put(ParsedRepository { files: vec![root] });
    world.put(source);
}

#[then("the Rust adapter finds 501 shared scopes and borrows the nearest scope without cloning")]
fn sharing(world: &mut crate::World) {
    let resolver = world.get::<CallResolver>();
    use std::sync::Arc;
    let source = world.get::<String>();
    let root = &world.get::<ParsedRepository>().files[0];
    let modules = resolver.modules.rust.as_ref().unwrap();
    let scopes = &modules.index.file_scopes["lib.rs"];
    assert_eq!(scopes.len(), 501);
    assert_eq!(scopes[0].identity, "crate");
    assert_eq!(scopes[1].identity, "crate::m499");
    assert_eq!(scopes[500].identity, "crate::m0");
    assert!(scopes.iter().all(|scope| Arc::ptr_eq(&scope.file, &scopes[0].file)));
    assert!(scopes.iter().all(|scope| Arc::ptr_eq(scope, &modules.index.scopes[&scope.identity][0])));
    let imported = resolver.imports.modules.rust.as_ref().unwrap();
    assert!(Arc::ptr_eq(&scopes[1], &imported.index.file_scopes["lib.rs"][1]));
    let count = Arc::strong_count(&scopes[1]);
    let nearest = modules.index.scopes_at(root, Some(source.rfind("pub fn").unwrap()), &modules.syntax);
    assert_eq!(nearest.len(), 1);
    assert!(std::ptr::eq(nearest[0], scopes[1].as_ref()));
    assert_eq!(Arc::strong_count(&scopes[1]), count);
    assert_eq!(modules.rust_symbols(root, "crate::m499", None).len(), 1);
    assert!(modules.rust_key(root, "crate::m499", None).is_some());
}

#[then("the Rust adapter rejects qualified Unicode receivers but not combining marks")]
fn receiver(world: &mut crate::World) {
    let tree = world.get::<tree_sitter::Tree>();
    assert!(!receiver_rejected(Some(tree.root_node()), Some("x\u{301}")));
    assert!(receiver_rejected(Some(tree.root_node()), Some("αⅧ::x")));
}
