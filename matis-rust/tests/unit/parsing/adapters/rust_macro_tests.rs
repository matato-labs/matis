//! Macro traversal semantics and deterministic shadow-scan work counts.
use super::*;

fn calls(root: Node<'_>, source: &[u8]) -> Vec<String> {
    let mut calls = vec![];
    visit_calls(root, source, &mut |site, source| {
        if site.node.kind() == "call_expression" {
            calls.push(text(field(site.node, &["function"]), source));
        }
    });
    calls
}

fn source_calls(source: &str) -> Vec<String> {
    let tree = syntax::parse("rust", source.as_bytes()).unwrap();
    assert!(!tree.root_node().has_error(), "{source}");
    calls(tree.root_node(), source.as_bytes())
}

use cucumber::{given, then, when};
#[given(regex = r"^the Rust macro parser receives (.+)$")]
fn input(world: &mut crate::World, source: String) {
    world.put(source);
}

#[when("the Rust macro parser visits the full file")]
fn visible(world: &mut crate::World) {
    world.put(source_calls(world.get::<String>()));
}

#[then(regex = r"^the Rust macro parser exposes (.+)$")]
fn exposed(world: &mut crate::World, names: String) {
    assert_eq!(world.get::<Vec<String>>(), &names.split_whitespace().filter(|n| *n != "nothing").collect::<Vec<_>>());
}

#[given(regex = r"^the Rust macro parser repeats (\d+) (standard|shadowed) print invocations$")]
fn repeated(world: &mut crate::World, count: usize, kind: String) {
    let (imports, call) =
        if kind == "standard" { ("", "println!(\"{}\", work());") } else { ("use custom::*;", "println!(hidden());") };
    world.put(format!("{imports} fn main() {{ {} }}", call.repeat(count)));
}

#[when("the Rust macro parser counts payload calls and shadow checks")]
fn count_visits(world: &mut crate::World) {
    let source = world.get::<String>();
    let tree = syntax::parse("rust", source.as_bytes()).unwrap();
    let root = tree.root_node();
    let mut cache = ShadowCache::default();
    let mut count = 0;
    visit(
        Traversal {
            root,
            source: source.as_bytes(),
            origin: (root, source.as_bytes()),
            offset: 0,
            opaque: false,
            parents: vec![],
        },
        &mut |site, _| count += usize::from(site.node.kind() == "call_expression"),
        &mut cache,
    );

    world.put((cache, count, walk(root).count()));
}

#[then(regex = r"^the Rust macro parser scans once for (\d+) payload calls$")]
fn scans(world: &mut crate::World, expected: usize) {
    let (cache, count, nodes) = world.take::<(ShadowCache, usize, usize)>();
    assert_eq!(count, expected);
    assert_eq!(cache.scans, 1);
    assert!(cache.nodes <= nodes);
    if count > 0 {
        assert_eq!(cache.nodes, nodes);
        assert!(cache.roots.is_empty());
    }
}

#[when("the Rust macro parser visits sibling payloads separately")]
fn siblings(world: &mut crate::World) {
    let source = world.get::<String>().as_bytes();
    let tree = syntax::parse("rust", source).unwrap();
    let root = tree.root_node();
    let traversal = Traversal { root, source, origin: (root, source), offset: 0, opaque: false, parents: vec![] };
    let mut cache = ShadowCache::default();
    let mut calls = vec![];
    for node in walk(root).filter(|node| node.kind() == "macro_invocation") {
        macro_sites(
            (node, &traversal),
            &mut |site, source| {
                if site.node.kind() == "call_expression" {
                    calls.push(text(field(site.node, &["function"]), source));
                }
            },
            &mut cache,
        );
        assert_eq!(cache.roots.len(), 1);
        assert!(cache.roots.contains_key(&root.id()));
    }

    world.put(calls);
}

#[when("the Rust macro parser visits just the function subtree")]
fn subtree(world: &mut crate::World) {
    let source = world.get::<String>().as_bytes();
    let tree = syntax::parse("rust", source).unwrap();
    let function = walk(tree.root_node()).find(|node| node.kind() == "function_item").unwrap();
    world.put(calls(function, source));
}

#[when("the Rust macro parser visits a shadowed file during a standard macro visit")]
fn reentrant(world: &mut crate::World) {
    let source = world.get::<String>().as_bytes();
    let tree = syntax::parse("rust", source).unwrap();
    let mut nested = false;
    visit_calls(tree.root_node(), source, &mut |site, _| {
        if site.node.kind() == "macro_invocation" {
            assert!(source_calls("use custom::*; fn main() { println!(hidden()); }").is_empty());
            nested = true;
        }
    });

    assert!(nested);
    world.put(calls(tree.root_node(), source));
}
