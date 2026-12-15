use super::{
    graph_options::{GraphOptions, Operation},
    options::UsageError,
    schema,
};

fn parse(args: &[&str]) -> anyhow::Result<GraphOptions> {
    let matches = schema::cli().try_get_matches_from(["matis", "graph"].into_iter().chain(args.iter().copied()))?;
    let (command, matches) = matches.subcommand_matches("graph").unwrap().subcommand().unwrap();
    GraphOptions::from_matches(command, matches)
}

use super::options_tests::unescape;
use cucumber::{given, then, when};
pub(super) const SPECIAL: [&str; 7] = ["a'b", "a\"b", "a\\b", "a\nb", "a\tb", "a\rb", "a\u{1b}b"];

#[when(regex = r"^CLI builds a find request with limit '(.*)'$")]
fn find(world: &mut crate::World, text: String) {
    world.put(parse(&["find", "brew", "--limit", &unescape(&text)]).unwrap().operation);
}
#[then(regex = r"^CLI searches for brew with at most (\d+) results$")]
fn results(world: &mut crate::World, expected: usize) {
    let Operation::Find(query, limit) = world.take::<Operation>() else { panic!("expected find request") };
    assert_eq!(query, "brew");
    assert_eq!(limit, expected);
}

#[given(regex = r"^CLI graph relations use whitespace U\+([0-9A-F]+)$")]
fn whitespace(world: &mut crate::World, code: String) {
    world.put(char::from_u32(u32::from_str_radix(&code, 16).unwrap()).unwrap());
}
#[when("CLI requests calls and references with blanks and duplicate calls")]
fn relations(world: &mut crate::World) {
    let space = world.get::<char>();
    let list = format!("{space}calls{space}, {space}, references, CALLS");
    world.put(parse(&["context", "brew", "--relations", &list]).unwrap().operation);
}
#[then("CLI requests CALLS and REFERENCES once in order")]
fn unique(world: &mut crate::World) {
    let Operation::Context(request) = world.take::<Operation>() else { panic!("expected context request") };
    assert_eq!(request.relations, ["CALLS", "REFERENCES"]);
}
fn error(args: &[&str]) -> anyhow::Error {
    parse(args).err().unwrap_or_else(|| panic!("expected error: {args:?}"))
}
fn usage_error(args: &[&str]) -> UsageError {
    let error = error(args).downcast::<UsageError>().unwrap();
    assert_eq!(error.command, format!("graph {}", args[0]));
    error
}
#[when("CLI requests only relation whitespace")]
fn blank(world: &mut crate::World) {
    let space = world.get::<char>().to_string();
    world.put(usage_error(&["context", "brew", "--relations", &space]));
}
#[then(regex = r"^CLI graph usage explains (.+)$")]
fn explains(world: &mut crate::World, marker: String) {
    let error = world.get::<UsageError>();
    assert!(error.message.contains(&marker), "{error}");
}

#[when("CLI builds find requests with malformed limits and special characters")]
fn malformed(world: &mut crate::World) {
    let errors = ["_1", "1_", "1__0", "²", "1.0", "0x10"]
        .into_iter()
        .chain(SPECIAL)
        .map(|text| (text, usage_error(&["find", "brew", "--limit", text])))
        .collect::<Vec<_>>();
    world.put(errors);
}
#[then("CLI graph usage quotes each malformed limit")]
fn quotes(world: &mut crate::World) {
    for (text, error) in world.get::<Vec<(&str, UsageError)>>() {
        let message =
            format!("Invalid value for '--limit': {} is not a valid integer range.", super::integers::repr(text));
        assert!(error.message.contains(&message), "{error}");
    }
}
#[when(regex = r"^CLI tries an out-of-range find limit '(.+)'$")]
fn overflow(world: &mut crate::World, text: String) {
    world.put(usage_error(&["find", "brew", "--limit", &unescape(&text)]));
}
#[then(regex = r"^CLI graph usage reports (.+) outside the limit range$")]
fn outside(world: &mut crate::World, number: String) {
    let error = world.get::<UsageError>();
    let message = format!("Invalid value for '--limit': {} is not in the range 1<=x<=100.", unescape(&number));
    assert!(error.message.contains(&message), "{error}");
}
#[given(regex = r"^the CLI graph request is (.+)$")]
fn graph_command(world: &mut crate::World, command: String) {
    world.put(command);
}

#[when(regex = r"^CLI sets (--\S+) to each of (.+)$")]
fn invalid_values(world: &mut crate::World, option: String, values: String) {
    let command = world.get::<String>();
    let errors = values
        .split(';')
        .map(|value| {
            let args = command.split_whitespace().chain([option.as_str(), value]).collect::<Vec<_>>();
            usage_error(&args)
        })
        .collect::<Vec<_>>();
    world.put(errors);
}
#[then(regex = r"^CLI rejects every value of (--\S+) before navigation$")]
fn invalid(world: &mut crate::World, option: String) {
    for error in world.get::<Vec<UsageError>>() {
        assert!(error.message.contains(&format!("Invalid value for '{option}'")), "{error}");
    }
}

#[when(regex = r"^CLI builds graph request (.+)$")]
fn request(world: &mut crate::World, args: String) {
    world.put(parse(&args.split_whitespace().collect::<Vec<_>>()));
}
#[then("CLI graph rejects the final depth as out of range")]
fn invalid_depth(world: &mut crate::World) {
    let error = world.take::<anyhow::Result<GraphOptions>>().err().unwrap().downcast::<UsageError>().unwrap();
    assert_eq!(error.command, "graph context");
    assert!(error.message.contains("-1 is not in the range"), "{error}");
}
#[then(regex = r"^CLI requests context depth (\d+)$")]
fn depth(world: &mut crate::World, expected: usize) {
    let Operation::Context(request) = world.take::<anyhow::Result<GraphOptions>>().unwrap().operation else {
        panic!("expected context")
    };
    assert_eq!(request.depth, expected);
}
#[then(regex = r"^CLI graph syntax error identifies (.+)$")]
fn syntax(world: &mut crate::World, marker: String) {
    let error = world.take::<anyhow::Result<GraphOptions>>().err().unwrap().downcast::<clap::Error>().unwrap();
    assert_eq!(error.exit_code(), 2);
    assert!(error.to_string().contains(&marker), "{error}");
}
