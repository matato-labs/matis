use super::parser::{parse_file, parse_files};
use crate::domain::models::SourceFile;
use anyhow::Result;
use std::path::PathBuf;

fn source(language: &str, text: &str) -> SourceFile {
    SourceFile {
        path: format!("test.{language}"),
        absolute_path: PathBuf::from(format!("test.{language}")),
        language: language.to_owned(),
        source: text.as_bytes().to_vec(),
    }
}

use crate::domain::models::{ParsedFile, ParsedRepository};
use cucumber::{gherkin::Step, given, then, when};

#[given(regex = r"^the parser receives (\w+) source$")]
fn input(world: &mut crate::World, language: String, step: &Step) {
    let text = step.docstring().unwrap();
    world.put(source(&language, text.strip_prefix('\n').unwrap_or(text)));
}

#[given("the parser receives Python with an invalid UTF-8 comment")]
fn bytes(world: &mut crate::World) {
    let mut input = source("python", "");
    input.source = b"#\xff\nrun()".to_vec();
    world.put(input);
}

#[when("the parser analyzes the source")]
fn analyze(world: &mut crate::World) -> Result<()> {
    world.put(parse_file(world.get::<SourceFile>().clone())?);
    Ok(())
}

#[then(regex = r"^the parser records calls (.+)$")]
fn calls(world: &mut crate::World, names: String) {
    assert_eq!(
        world.get::<ParsedFile>().calls.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(),
        names.split_whitespace().collect::<Vec<_>>()
    );
}

#[then("the parser links the decorated child to Base and distinguishes local and instance calls")]
fn python(world: &mut crate::World) {
    let file = world.get::<ParsedFile>();
    assert_eq!(file.symbols.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Child", "run"]);
    assert_eq!(file.symbols[0].decorators, ["@decorate"]);
    assert_eq!(file.inheritances[0].target_name, "Base");
    assert_eq!(file.calls.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["helper", "work"]);
    assert!(file.calls[0].bare_target);
    assert_eq!(file.calls[1].qualifier.as_deref(), Some("self"));
}

#[then("the parser records a callback function and a qualified component reference")]
fn component(world: &mut crate::World) {
    let file = world.get::<ParsedFile>();
    assert!(file.symbols.iter().any(|s| s.name == "run" && s.kind == "function"));
    let component = file.calls.iter().find(|call| call.name == "CoffeeCard").unwrap();
    assert_eq!(component.relationship, "REFERENCES");
    assert_eq!(component.qualifier.as_deref(), Some("cards"));
}

#[then("the parser locates the bare helper call in the original macro payload")]
fn helper(world: &mut crate::World) {
    let file = world.get::<ParsedFile>();
    let helper = &file.calls[1];
    assert_eq!(&file.source.source[helper.start_byte..helper.end_byte], b"helper()");
    assert!(helper.bare_target);
}

#[then("the parser does not expose the hidden call")]
fn opaque(world: &mut crate::World) {
    assert!(!world.get::<ParsedFile>().calls.iter().any(|c| c.name == "hidden"));
}

#[then(regex = r"^the parser records call lines (.+)$")]
fn lines(world: &mut crate::World, expected: String) {
    let lines = world.get::<ParsedFile>().calls.iter().map(|c| format!("{}:{}", c.name, c.line)).collect::<Vec<_>>();
    assert_eq!(lines.join(" "), expected);
}

#[then("the parser reports a syntax error with a line number")]
fn broken(world: &mut crate::World) {
    assert!(world.get::<ParsedFile>().parse_error.as_ref().unwrap().starts_with("Syntax error at line "));
}

#[then("the parser hashes the original bytes and locates the call at byte 5")]
fn hash(world: &mut crate::World) {
    let file = world.get::<ParsedFile>();
    let input = world.get::<SourceFile>();
    assert_eq!(file.source.source, input.source);
    assert_eq!(file.calls[0].start_byte, 5);
    use sha2::{Digest, Sha256};
    assert_eq!(file.content_hash, format!("{:x}", Sha256::digest(&input.source)));
}

#[given(regex = r"^the parser batch contains (.+)$")]
fn batch(world: &mut crate::World, paths: String) {
    let files = paths
        .split_whitespace()
        .filter(|p| *p != "nothing")
        .map(|path| SourceFile { path: path.to_owned(), ..source("python", "") })
        .collect::<Vec<_>>();
    world.put(files);
}

#[given("the parser batch includes an unknown grammar")]
fn bad_grammar(world: &mut crate::World) {
    world.get_mut::<Vec<SourceFile>>().push(source("not-a-grammar", ""));
}

#[when("the parser analyzes the batch")]
fn parse_batch(world: &mut crate::World) {
    let input = world.take::<Vec<SourceFile>>();
    world.put(parse_files(input));
}

#[then(regex = r"^the parser returns files (.+)$")]
fn order(world: &mut crate::World, paths: String) {
    let repo = world.get::<Result<ParsedRepository>>().as_ref().unwrap();
    assert_eq!(
        repo.files.iter().map(|f| f.source.path.as_str()).collect::<Vec<_>>(),
        paths.split_whitespace().filter(|p| *p != "nothing").collect::<Vec<_>>()
    );
}

#[then("the parser rejects the batch")]
fn rejected(world: &mut crate::World) {
    assert!(world.get::<Result<ParsedRepository>>().is_err());
}

#[when(regex = r"^the parser attempts unsupported (\w+) input$")]
fn unsupported(world: &mut crate::World, language: String, step: &Step) {
    world.put(parse_file(source(&language, step.docstring().map_or("", String::as_str))));
}

#[then("the parser refuses the unsupported grammar")]
fn refused(world: &mut crate::World) {
    assert!(world.get::<Result<ParsedFile>>().is_err());
}
