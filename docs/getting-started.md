# Run your first analysis

Install Git and a current stable Rust toolchain with Cargo. You need a local project with source files. Matis does not clone the project for you.

## Install both commands

```sh
git clone https://github.com/matato-labs/matis.git
cd matis
cargo install --path matis-rust --locked --bins
matis --version
```

Expect a version number. Cargo installs `matis` and `matis-migrate`. Add Cargo's binary directory (usually `$HOME/.cargo/bin`) to `PATH` if the shell cannot find them. See the [binary definitions](../matis-rust/Cargo.toml).

## Measure before you enforce limits

Change to the root of the project you want to analyze. Run:

```sh
matis report -f .
matis check -f .
```

Both commands read current files and print Markdown. Neither needs SQLite or a server. The report shows measurements even if they exceed limits. Read `N/A` as unavailable, not zero. The check uses `matis.json` in the analyzed folder or the [default limits](how-to-use.md) if the file is absent.

For example, if `maxParameters` is 3, a function with four declared inputs exceeds the limit. Inspect the function and its callers before changing the interface. Fix [analysis findings](check-fixes.md#analysis) first. Run the project's tests and repeat the check from the same root.

For automation, add `--format json`. Keep stderr separate. A successful check exits 0. Exit 1 can mean findings **or** a command failure. Usage errors exit 2. See [command dispatch](../matis-rust/src/matis/cli/commands.rs).

## Control which files count

To exclude generated code from analysis only, add patterns to `.matisignore`:

```gitignore
/vendor/
*.generated.ts
```

A root `.gitignore` enables Git ignore rules, including nested files. Without it, Matis uses built-in directory exclusions. Matis also reads nested `.matisignore` files. A `!` exception cannot restore a Git-ignored file or a file under an excluded directory. See [source discovery](../matis-rust/src/matis/parsing/discovery.rs).

Keep files in the analysis if you only need a fan-in or fan-out exception. Use [`fanExclude`](how-to-use.md) instead.
