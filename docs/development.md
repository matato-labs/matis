# Develop Matis

Start at the checkout root with stable Rust, Cargo, rustfmt and Clippy. Use Node 24 for offline viewer tests. Follow [AGENTS.md](../AGENTS.md) for the checks that apply to your change. For documentation alone, verify text, links and commands against source. Skip runtime suites and Matis analysis.

## Find the change point

- For CLI flags, start with the [command schema](../matis-rust/src/matis/cli/schema.rs). Test the parser directly.
- For language extraction, extend [Tree-sitter queries](../matis-rust/src/matis/parsing/queries/) first. Use adapters for normalization or semantics that queries cannot express.
- For a check, review [configuration](../matis-rust/src/matis/metrics/config.rs) and [finding generation](../matis-rust/src/matis/metrics/check.rs). Update [fix guidance](check-fixes.md) if needed.
- For storage changes, follow [service ownership](architecture.md). Register SQL revisions in the [migration module](../matis-rust/src/matis/persistence/migrations/mod.rs). Test with a disposable database.

## Test a Rust change

Put isolated tests in [unit](../matis-rust/tests/unit/) and real filesystem, process and database contracts in [integration](../matis-rust/tests/integration/). Keep intentional violations in [language samples](../matis-rust/tests/code_samples/). Review [snapshot changes](../matis-rust/tests/snapshots/) against the expected behavior.

Run the fast suite while editing:

```sh
cargo test --manifest-path matis-rust/Cargo.toml --locked --lib --test unit -- --skip integration_tests
```

Before submitting executable changes, run the full checks:

```sh
cargo test --manifest-path matis-rust/Cargo.toml --locked --all-targets
cargo build --manifest-path matis-rust/Cargo.toml --release --locked --bins
cargo fmt --manifest-path matis-rust/Cargo.toml --check
cargo clippy --manifest-path matis-rust/Cargo.toml --locked --all-targets -- -D warnings
cargo run --manifest-path matis-rust/Cargo.toml --locked --bin matis -- check --f .
```

Expect all commands to exit 0. The full suite includes private integration tests that `--test integration` alone misses. For viewer or embedded graph changes, also run `node --test matis-rust/tests/unit/cli/graph_html.test.mjs` and inspect a [temporary HTML export](graph.md) in a browser.

## Bound an agent's work

Run the whole-project check for executable changes. Do not relax limits, ignore files or rewrite snapshots just to pass. Report remaining failures. Ask before migrating shared data, replacing an index or executing configured test commands in an unfamiliar checkout. For [mutation testing](mutation-testing.md), inspect [target definitions](../matis.json) and select affected code and consumers only. Do not default to `--target all`.
