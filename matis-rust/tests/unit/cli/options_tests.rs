use super::options::{Options, json_dump};
use serde_json::json;

fn options(command: &str, args: &[&str]) -> Result<Options, clap::Error> {
    let matches = super::schema::cli()
        .try_get_matches_from(std::iter::once("matis").chain(command.split_whitespace()).chain(args.iter().copied()))?;
    let mut selected = &matches;
    for name in command.split_whitespace() {
        selected = selected.subcommand_matches(name).unwrap();
    }
    Ok(Options::from_matches(command, selected))
}

use cucumber::{then, when};
type Parsed = Result<Options, clap::Error>;

pub(super) fn unescape(value: &str) -> String {
    value
        .replace("[space]", " ")
        .replace("[U+0085]", "\u{85}")
        .replace("[U+00A0]", "\u{a0}")
        .replace("[U+001C]", "\u{1c}")
        .replace("[U+001F]", "\u{1f}")
        .replace("[tab]", "\t")
        .replace("[newline]", "\n")
        .replace("[100 nines]", &"9".repeat(100))
}
#[when(regex = r"^CLI parses options for '([^']+)' with '(.*)'$")]
fn parse(world: &mut crate::World, command: String, args: String) {
    world.put(options(&command, &args.split_whitespace().collect::<Vec<_>>()));
}
fn parsed(world: &crate::World) -> &Options {
    world.get::<Parsed>().as_ref().unwrap()
}
#[then(regex = r"^CLI passes option (\S+) as (.+)$")]
fn value(world: &mut crate::World, name: String, expected: String) {
    assert_eq!(parsed(world).get(&name, ""), expected);
}
#[then(regex = r"^CLI passes positional arguments (.+)$")]
fn positional(world: &mut crate::World, expected: String) {
    assert_eq!(parsed(world).positional, expected.split_whitespace().collect::<Vec<_>>());
}
#[then(regex = r"^CLI report saving is (enabled|disabled)$")]
fn saving(world: &mut crate::World, state: String) {
    assert_eq!(parsed(world).has("--save"), state == "enabled");
}
#[then("CLI rejects these options")]
fn rejects(world: &mut crate::World) {
    assert!(world.get::<Parsed>().is_err());
}
#[then(regex = r"^CLI option parsing stops with (InvalidValue|DisplayHelp)$")]
fn stops(world: &mut crate::World, reason: String) {
    let error = world.get::<Parsed>().as_ref().err().unwrap();
    assert_eq!(format!("{:?}", error.kind()), reason);
}
#[when(regex = r"^CLI reads the find limit '(.*)'$")]
fn limit(world: &mut crate::World, text: String) {
    let parsed = options("graph find", &["brew", "--limit", &unescape(&text)]).unwrap();
    world.put(parsed.number("--limit", 10, (1, 100)).map_err(|e| e.to_string()));
}
#[then(regex = r"^CLI reads a limit of (\d+)$")]
fn number(world: &mut crate::World, n: usize) {
    assert_eq!(world.get::<Result<usize, String>>(), &Ok(n));
}
#[then(regex = r"^CLI reports a limit error: (.+)$")]
fn invalid(world: &mut crate::World, reason: String) {
    assert_eq!(
        world.get::<Result<usize, String>>(),
        &Err(format!("Invalid value for '--limit': {}", unescape(&reason)))
    );
}
#[when("CLI reads a 500-digit source start line")]
fn start(world: &mut crate::World) {
    let huge = "1234567890".repeat(50);
    let line =
        options("graph source", &["brew", "--start-line", &huge]).unwrap().integer("--start-line", 1, 1).unwrap();
    world.put((huge, line.to_string()));
}
#[then("CLI retains every source line digit")]
fn exact(world: &mut crate::World) {
    let (expected, actual) = world.get::<(String, String)>();
    assert_eq!(expected, actual);
}
#[when("CLI serializes compact JSON with quoted punctuation and Unicode")]
fn dump(world: &mut crate::World) {
    let value = json!({"quoted": "\"a,b:c\\\"", "values": [1, true, null, "café"]});
    world.put(json_dump(&value));
    world.put(value);
}
#[then("CLI preserves strings and spaces array separators")]
fn unchanged(world: &mut crate::World) {
    let dump = world.get::<String>();
    assert_eq!(&serde_json::from_str::<serde_json::Value>(dump).unwrap(), world.get::<serde_json::Value>());
    assert!(dump.contains("[1, true, null, \"café\"]"));
}
