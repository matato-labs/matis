# Tree-sitter queries and adapters

Prefer Tree-sitter queries in `.scm` files under `matis-rust/src/matis/parsing/queries/` for language extraction. Add or extend these queries before changing adapter code. Use adapter code only when `.scm` queries cannot express the required behavior, such as normalization or semantic processing. Keep query patterns in `.scm` files, not in Rust adapters.

# Rust testing strategy: behavior-driven development (BDD)

Use cucumber-rs for decisions, failure modes, and workflows. Use language snapshots for the complete analyzer output of a sample project. For example, a snapshot captures the Python graph. A scenario checks that failed discovery leaves the previous graph available.

## Write the scenario first

Before changing behavior, find the relevant `.feature` file in `matis-rust/tests/features/` or create one. Describe one rule in domain terms. Use `Given` for the initial state, `When` for the action, and `Then` for the observable result. For a regression, reproduce the failure before you fix it. Run the same scenario after the fix.

Reuse existing Rust steps. Do not hide setup, action, and assertions in one step. Use a `Scenario Outline` with `Examples` when only the data changes. Tag each feature by domain so mutation targets in `matis.json` can select it. Add `@fast` only to isolated scenarios that do not start processes or open databases.

## Choose the test boundary

Paths below are relative to `matis-rust/tests/`.

- Use `features/lib/` (`--lib`) for private logic. Keep short private steps beside their functions. Use `#[cfg(test)]` and `#[path]` for private test modules. Do not expose private code for tests.
- Use `features/external/` (`--test bdd`) for public APIs, CLI processes, and external tools. Keep isolated steps in `unit/` and real process, database, and pipeline steps in `integration/`. Test CLI options through the parser without starting a process.

Both targets use `bdd/world.rs`. Store fixtures and results in each scenario's `World`. Keep temporary directories there until the scenario ends. Do not share state between scenarios.

## Language snapshots

Reserve standalone `#[test]` cases for comparisons with checked-in snapshots in the `snapshots` target. Run `cargo test --manifest-path matis-rust/Cargo.toml --locked --test snapshots` and inspect the expected and actual output before changing a baseline. Add a Cucumber scenario for any independent behavior, even when it uses the same sample.

Use code samples and snapshot tests to cover language features without many separate tests. Add new language features and metrics to the samples in `matis-rust/tests/code_samples/`. Keep the checked-in snapshots in `matis-rust/tests/snapshots/`. Python samples are analyzer inputs, not a Python importer.

# Checks

Run commands from the repository root. Run only checks for changed components and affected consumers.

- For importer changes (`matis-rust/`), run the Rust checks.
- For offline graph changes, run the Rust and browser projection checks. This includes changes to the embedded data contract.
- For build, dependency, or CI changes, run checks for the affected components.
- For documentation-only changes, check text and command accuracy. Do not run runtime suites or Matis analysis.

## Rust importer

Use the fast Cucumber suite during development:

```sh
cargo test --manifest-path matis-rust/Cargo.toml --locked --lib --test bdd -- --tags @fast
```

Use `--lib -- --tags @resolution` for private resolution scenarios, `--test bdd -- --tags @metrics` for public metrics scenarios, and `--test snapshots` for language snapshots. The full suite needs Node 24, Git, and Python 3.11 or later. See `TEST_PERFORMANCE.md`.

Run all checks before completion:

```sh
cargo test --manifest-path matis-rust/Cargo.toml --locked --all-targets
cargo build --manifest-path matis-rust/Cargo.toml --release --locked --bins
cargo fmt --manifest-path matis-rust/Cargo.toml --check
cargo clippy --manifest-path matis-rust/Cargo.toml --locked --all-targets -- -D warnings
```

Tests must isolate temporary files, databases, and ports. Keep the language samples' intentional complexity, size, parameter, and import-cycle violations. Review snapshot changes against the sample and analyzer changes.

## Mutation testing

Mutation testing is slow because each mutation starts its selected test commands. Inspect `mutations.targets` in root `matis.json`, including each target's `sources` and `command`. Select only targets that cover changed code and affected consumers. Do not run a full campaign by default.

Build the CLI first, then run it from the repository root:

```sh
cargo build --manifest-path matis-rust/Cargo.toml --release --locked --bins
matis-rust/target/release/matis mutations run --folder . --target complexity,parsing
```

Replace the example targets with relevant targets. `--target` accepts comma-separated names or `all`. Omit it for interactive selection; non-interactive runs must pass it explicitly. Use `--target all` only when requested or when a broad audit is justified. Mutation targets run Rust tests. They do not replace the component checks or whole-project Matis analysis.

## Offline graph viewer

The viewer is part of the Rust binary. Run the projection tests with Node 24 (no package install):

```sh
cargo test --manifest-path matis-rust/Cargo.toml --locked --test bdd -- --tags @viewer
```

For browser checks, generate a file with `matis graph html -f <sample> -o <temporary-directory>/index.html`. See `docs/graph.md`.

# Matis

For executable changes, run Matis once against the entire repository, not just changed files. Skip this for documentation-only changes.

```sh
cargo run --manifest-path matis-rust/Cargo.toml --locked --bin matis -- check --f .
```
