use super::schema::cli;
use clap::error::ErrorKind;
use cucumber::{given, then, when};

#[given("CLI loads its command definitions")]
fn schema(world: &mut crate::World) {
    world.put(cli());
}
#[then("CLI command definitions are consistent")]
fn consistent(world: &mut crate::World) {
    world.take::<clap::Command>().debug_assert();
}

#[when(regex = r"^CLI validates command (matis.*)$")]
fn validate(world: &mut crate::World, command: String) {
    world.put(cli().try_get_matches_from(command.split_whitespace()).unwrap_err());
}
#[then("CLI prints the package version on standard output")]
fn version(world: &mut crate::World) {
    let error = world.get::<clap::Error>();
    assert_eq!(error.kind(), ErrorKind::DisplayVersion);
    assert_eq!(error.exit_code(), 0);
    assert!(!error.use_stderr());
    assert_eq!(error.to_string(), format!("matis {}\n", env!("CARGO_PKG_VERSION")));
}
#[then("CLI offers generated help on standard output")]
fn help(world: &mut crate::World) {
    let error = world.get::<clap::Error>();
    assert_eq!(error.kind(), ErrorKind::DisplayHelp);
    assert_eq!(error.exit_code(), 0);
    assert!(!error.use_stderr());
    let help = error.to_string();
    assert!(help.contains("Usage:") && help.contains("--help"), "{help}");
}
#[then("CLI shows graph find usage")]
fn usage(world: &mut crate::World) {
    assert!(world.get::<clap::Error>().to_string().contains("Usage: matis graph find"));
}
#[then("CLI reports status 2 and directs the caller to help on standard error")]
fn syntax(world: &mut crate::World) {
    let error = world.get::<clap::Error>();
    assert_eq!(error.exit_code(), 2);
    assert!(error.use_stderr());
    assert!(error.to_string().contains("--help"), "{error}");
}

#[when(regex = r"^CLI receives quotes and control characters after (matis.*)$")]
fn special(world: &mut crate::World, command: String) {
    let errors = super::graph_options_tests::SPECIAL
        .map(|value| cli().try_get_matches_from(command.split_whitespace().chain([value])).unwrap_err());
    world.put(errors);
}
#[then(regex = r"^CLI rejects every value with a diagnostic containing (.+)$")]
fn diagnostics(world: &mut crate::World, marker: String) {
    for error in world.get::<[clap::Error; 7]>() {
        assert_eq!(error.exit_code(), 2);
        assert!(error.use_stderr());
        let message = error.to_string();
        assert!(message.contains("error:") && message.contains("--help") && message.contains(&marker), "{message}");
    }
}
