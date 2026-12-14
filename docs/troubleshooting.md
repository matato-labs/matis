# Troubleshoot Matis

## The shell cannot find a command

Run `command -v matis` and `command -v matis-migrate` in your shell. If either is missing, [install both binaries](getting-started.md). If an option fails, compare `matis --version` and the subcommand's `--help` with the [CLI schema](../matis-rust/src/matis/cli/schema.rs). For example, put `--project` before `html` and `--output` after it.

## The check failed but the report worked

A report measures code without enforcing limits. Run `matis check -f . --format json` from the project root. For status 1, look for findings on stdout or an error on stderr. Check the root `matis.json` for invalid values. Resolve [analysis failures](check-fixes.md#analysis) before changing code to meet a limit.

## A file or dependency is missing

Check the analyzed root and [ignore rules](getting-started.md#control-which-files-count). Then compare a fresh report with the saved graph. The viewer hides conventional test files and unresolved targets. Measurements still include test dependencies. Type-only imports can affect dependency counts without creating a runtime cycle. Static analysis cannot resolve every call. Confirm the source before removing code.

## The database is missing or the graph is stale

Check `DATABASE_PATH` in the shell that runs each command. Back up existing data, then follow the [migration and indexing steps](graph-queries.md). If `matis projects` shows the wrong project, verify the path before writing anything. Use its ID to disambiguate names.

After edits, saved queries can show old relationships. Verified source reads and saved mutation requests can reject changed files. Reindex from the intended root, then repeat `find` to obtain current keys. If a revision guard fails, restart the query sequence on the new revision. For a fresh view without a database, use [an HTML export](graph.md).

## HTML does not open

Use an existing writable output directory and omit `--open`. Open the resulting file directly in a browser with JavaScript enabled. Regenerate it after changes. Refreshing the browser alone cannot update the embedded data.

## No mutations ran

Check `mutations.rules`, language mappings and the target's `sources` patterns. Run [manifest inspection](mutation-testing.md) before execution. If the run stopped during restoration, stop all writers and compare the affected file with your clean baseline before retrying.

For a suspected security issue, follow [SECURITY.md](../SECURITY.md). Keep source excerpts, HTML exports and test logs private.
