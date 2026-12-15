# Rust test suites

Use a language snapshot when the contract is the complete output for a sample project. Use a Cucumber scenario when the contract is a decision, a failure mode, or a workflow. For example, a snapshot captures the Python graph. A scenario checks that failed discovery leaves the previous graph available.

## Run the tests

Run commands from the repository root. The full suite uses Git, Python 3.11 or later, and Node 24. Only the release scenarios run Python. The mutation scenarios start the Rust test executable as a child process. Python source samples are analyzer inputs, not executable test helpers. The suite does not need a separate Gherkin runner or an npm install.

```sh
# All scenarios and language snapshots
cargo test --manifest-path matis-rust/Cargo.toml --locked --all-targets

# Language snapshots only
cargo test --manifest-path matis-rust/Cargo.toml --locked --test snapshots

# Isolated logic without starting CLI processes or opening databases
cargo test --manifest-path matis-rust/Cargo.toml --locked --lib --test bdd -- --tags @fast

# Command parsing and end-to-end CLI behavior
cargo test --manifest-path matis-rust/Cargo.toml --locked --lib --test bdd -- --tags @cli

# One private behavior or one public workflow
cargo test --manifest-path matis-rust/Cargo.toml --locked --lib -- --tags @resolution
cargo test --manifest-path matis-rust/Cargo.toml --locked --test bdd -- --tags @viewer
```

`--lib` runs `tests/features/lib/`. It can reach private code without changing the public API. `--test bdd` runs `tests/features/external/` against public APIs, real binaries, the offline viewer modules and the release script. A filter must select steps in each requested target. For example, use only `--test bdd` with `@release` or `@metrics`. Use `--name 'part of a scenario name'` instead of `--tags` to select by name. Do not send Cucumber arguments to the snapshot target. It uses the standard Rust test harness.

Cucumber fails on invalid features, undefined steps, failed assertions and empty selections. The runner excludes `@unix` on other platforms. Manual timings stay out of normal runs, including filtered runs. Run them separately, one at a time:

```sh
cargo test --manifest-path matis-rust/Cargo.toml --locked --lib -- --include-manual --tags @manual --concurrency 1
```

## Add coverage

For snapshots, edit the analyzer inputs in `matis-rust/tests/code_samples/`. Check the reference output in `matis-rust/tests/snapshots/` against the intended language change. `tests/snapshots.rs` loads only snapshot comparisons.

For behavior, start with a `.feature` file. Express the input, action and observable result in domain terms. Use a scenario outline when one rule covers several cases. Tag the feature by domain and add `@fast` to isolated examples. The mutation commands in `matis.json` select these tags.

```gherkin
Scenario: A missing lockfile package prevents a partial update
  Given the manifest declares version 0.1.0
  And the lockfile has no packages
  When the release job stamps version 0.1.1
  Then the release job reports a missing lockfile package and leaves the manifest unchanged
```

Reuse step definitions across examples. Keep isolated steps in `tests/unit/` and process, database and pipeline steps in `tests/integration/`. Use `#[path]` inside a `#[cfg(test)]` module for private access. The two Cucumber targets share `tests/bdd/world.rs`. Each scenario gets a new `World`. Store one fixture or observation per type. Use a named struct if two values have the same type. Keep temporary directories alive in the world until the scenario ends.
