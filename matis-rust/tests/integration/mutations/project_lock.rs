use super::*;
use cucumber::{given, then, when};

#[given("a mutation runner with inherited project lock descriptors")]
fn inherited(world: &mut crate::World) -> Result<()> {
    let project = tempfile::tempdir()?;
    let config = MutationConfig::default();
    let runner = MutationRunner::new(project.path(), &config)?;
    let inherited = runner._project_locks.iter().map(|lock| lock.0.try_clone()).collect::<std::io::Result<Vec<_>>>()?;
    assert!(MutationRunner::new(project.path(), &config).is_err());
    // Drop the runner while the descriptor clones remain live, as after a fork.
    drop(runner);
    world.put(project);
    world.put(inherited);
    Ok(())
}

#[when("a replacement mutation runner starts before the inherited descriptors close")]
fn replacement(world: &mut crate::World) -> Result<()> {
    let inherited = world.take::<Vec<std::fs::File>>();
    let project = world.get::<tempfile::TempDir>();
    let config = MutationConfig::default();
    let runner = MutationRunner::new(project.path(), &config)?;
    drop(inherited);
    assert!(MutationRunner::new(project.path(), &config).is_err());
    drop(runner);
    Ok(())
}

#[then("the mutation project unlocks when the replacement runner exits")]
fn unlocked(world: &mut crate::World) {
    assert!(MutationRunner::new(world.get::<tempfile::TempDir>().path(), &MutationConfig::default()).is_ok());
}
