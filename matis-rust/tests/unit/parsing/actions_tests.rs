use super::*;
use crate::domain::models::SourceFile;
use cucumber::{gherkin::Step, given, then, when};
#[given("the Java action parser has an imported Cup and a shadowing declaration")]
fn java(world: &mut crate::World, step: &Step) {
    let source = step.docstring().unwrap().trim_start();
    world.put(SourceFile {
        path: "Example.java".into(),
        absolute_path: "/repo/Example.java".into(),
        language: "java".into(),
        source: source.as_bytes().to_vec(),
    });
}

#[when("the Java action parser resolves receivers and constructors")]
fn resolve(world: &mut crate::World) {
    let source = world.get::<SourceFile>();
    let tree = super::super::syntax::parse("java", &source.source).unwrap();
    assert!(!tree.root_node().has_error());
    let mut actions = Vec::new();
    visit(&ParsedSyntax { source, root: tree.root_node() }, |action| actions.push(action));

    world.put(actions);
}

#[then("the Java action parser reports these qualifications in source order")]
fn qualifications(world: &mut crate::World, step: &Step) {
    let rows = &step.table().unwrap().rows[1..];
    let actions = world.get::<Vec<Action>>();
    assert_eq!(actions.len(), rows.len());
    for (action, row) in actions.iter().zip(rows) {
        assert_eq!(action.line, row[0].parse::<usize>().unwrap());
        assert_eq!(action.name, row[1]);
        assert_eq!(action.qualified.as_deref(), (row[2] != "-").then_some(row[2].as_str()));
    }
}
