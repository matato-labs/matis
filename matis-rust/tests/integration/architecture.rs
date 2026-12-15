#[path = "architecture/ownership.rs"]
mod ownership;

use cucumber::{given, then, when};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

fn source_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(source_files(&path));
        } else if path.extension().is_some_and(|value| value == "rs") {
            files.push(path);
        }
    }
    files
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src/matis")
}

fn rust_tree(source: &str) -> tree_sitter::Tree {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_language_pack::get_language("rust").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    assert!(!tree.root_node().has_error(), "Invalid Rust: {source}");
    tree
}

fn boundary_references<'a>(source: &'a str, forbidden: &[&str]) -> BTreeSet<&'a str> {
    let tree = rust_tree(source);
    matis::syntax::walk(tree.root_node())
        .filter(|node| {
            matches!(
                node.kind(),
                "use_declaration" | "scoped_identifier" | "scoped_type_identifier" | "field_expression"
            )
        })
        .flat_map(matis::syntax::walk)
        .filter(|node| matches!(node.kind(), "identifier" | "field_identifier"))
        .map(|node| &source[node.byte_range()])
        .filter(|name| forbidden.contains(name))
        .collect()
}

fn assert_factory_reexports(source: &str) {
    let tree = rust_tree(source);
    for item in matis::syntax::named_children(tree.root_node()) {
        if matches!(item.kind(), "line_comment" | "block_comment") {
            continue;
        }
        assert_eq!(item.kind(), "use_declaration", "Factories must contain only reexports");
        assert!(matis::syntax::named_children(item).iter().any(|node| node.kind() == "visibility_modifier"));
        assert_eq!(
            boundary_references(&source[item.byte_range()], &["bootstrap"]),
            BTreeSet::from(["bootstrap"]),
            "Factories must reexport bootstrap"
        );
    }
}

struct Sources(Vec<(PathBuf, String)>);

#[given("the architecture review includes all Matis Rust modules")]
fn sources(world: &mut crate::World) {
    let native = root();
    let files = source_files(&native)
        .into_iter()
        .map(|file| {
            let relative = file.strip_prefix(&native).unwrap().to_owned();
            (relative, fs::read_to_string(file).unwrap())
        })
        .collect();
    world.put(Sources(files));
}

#[then("the architecture permits only bootstrap to compose storage and factories to reexport it")]
fn storage_construction(world: &mut crate::World) {
    for (file, source) in &world.get::<Sources>().0 {
        let relative = file.as_path();
        // Bootstrap owns composition; persistence owns its internal storage calls.
        if relative == Path::new("bootstrap.rs") || relative.starts_with("persistence") {
            continue;
        }
        if relative == Path::new("services/factories.rs") {
            assert_factory_reexports(source);
            continue;
        }
        let forbidden: &[&str] = if relative.starts_with("services") {
            &["persistence", "bootstrap", "factories"]
        } else {
            &["persistence"]
        };
        let references = boundary_references(source, forbidden);
        assert!(references.is_empty(), "{} crosses the composition boundary: {references:?}", file.display());
    }
}

#[given(expr = "the architecture review examines {word}")]
fn module(world: &mut crate::World, file: String) {
    world.put(fs::read_to_string(root().join(file)).unwrap());
}

#[given("the architecture review examines this Rust source")]
fn snippet(world: &mut crate::World, step: &cucumber::gherkin::Step) {
    world.put(step.docstring.clone().unwrap());
}

#[when(regex = r"^the architecture review checks for references to (.+)$")]
fn scan(world: &mut crate::World, forbidden: String) {
    let names: Vec<_> = forbidden.split_whitespace().collect();
    let found: BTreeSet<String> =
        boundary_references(world.get::<String>(), &names).into_iter().map(str::to_owned).collect();
    world.put(found);
}

#[then("the architecture review finds no forbidden dependencies")]
fn isolated(world: &mut crate::World) {
    assert_eq!(world.get::<BTreeSet<String>>(), &BTreeSet::new());
}

#[then(expr = "the architecture review detects only {word}")]
fn detected(world: &mut crate::World, name: String) {
    assert_eq!(world.get::<BTreeSet<String>>(), &BTreeSet::from([name]));
}
