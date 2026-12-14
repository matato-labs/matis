# Query a saved graph

Use the [offline viewer](graph.md) for a visual inspection. Use these CLI queries for repeatable results or to give an agent a small set of relevant symbols.

## Save a snapshot

[Install both commands](getting-started.md). Back up existing data before migration. The [database path](../matis-rust/src/matis/persistence/database.rs) defaults to `$XDG_DATA_HOME/matis/matis.sqlite` or `$HOME/.local/share/matis/matis.sqlite`. To isolate a database, set `DATABASE_PATH` to the same absolute filename for every command, including migration.

From the target project root:

```sh
matis-migrate
matis index -f .
matis projects
matis graph overview
```

Run the migration before first use and after schema upgrades. Indexing replaces the saved graph and prints `repositoryId`, `schemaVersion` and `stats`. The project list shows registered projects. The overview shows graph counts and root nodes. Neither query refreshes the index.

By default, queries use the indexed folder containing the working directory. To select a project explicitly, run `matis graph --project ID overview`. Replace `ID` with the repository ID. Use `matis graph --project ID --revision REVISION overview` to reject a different `graphRevision`, not to retrieve an older snapshot.

## Trace a caller

Replace `parse` with a symbol name or file path. Copy the exact `stableKey` from the matching node into `KEY` below. Keep the quotes. Replace `CALLER` with a caller's key from the context result.

```sh
matis graph find parse --limit 10
matis graph show 'KEY'
matis graph context 'KEY' --direction in --relations CALLS --depth 1
matis graph path 'CALLER' 'KEY' --relations CALLS --max-depth 3
matis graph source 'KEY' --format text --max-lines 40
```

`show` includes ancestors. Incoming `CALLS` edges identify direct callers at depth 1. The path query follows outgoing edges by default. Without `--relations`, traversal includes both `CALLS` and `REFERENCES`. For file dependencies, use file keys and `--relations IMPORTS`.

Check `truncated` and traversal boundaries before drawing conclusions. Narrow the query or continue from an expandable boundary. For a folder, use `matis graph children 'KEY' --limit 20 --offset 0` and pass `nextOffset` as the next offset until it is null.

`source` verifies local files against the snapshot. Omit `--format text` for JSON and use `nextStartLine` with `--start-line` to continue an excerpt. Do not send private excerpts to an external service without permission.

See the [command schema](../matis-rust/src/matis/cli/schema.rs) for limits and [navigation service](../matis-rust/src/matis/services/navigation.rs) for response fields.
