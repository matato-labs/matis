# Test one mutation target

Use mutation testing to find behavior that passing tests do not protect. Start with a trusted project, a clean disposable checkout and a working test environment.

## Inspect without execution

```sh
matis mutations --rules
matis mutations -f .
```

The first command lists supported replacements. The second prints JSON manifests without editing files or running tests. Each edit applies to the original bytes, not to the result of the previous edit. No rules means no edits. See the [rule catalog and manifest format](../matis-rust/MUTATIONS.md).

For example, in a Rust project with a `pricing` test filter, merge this section into the root `matis.json`:

```json
{
  "mutations": {
    "rules": ["comparison.less-to-less-equal"],
    "targets": {
      "pricing": {
        "sources": ["src/pricing/**"],
        "command": ["cargo", "test", "pricing"],
        "timeoutSeconds": 120
      }
    }
  }
}
```

Run `cargo test pricing` first. Confirm that the intended tests actually ran and passed. Inspect the manifests again. Look for a supported `<` comparison in the selected directory.

## Execute and review

**Only run trusted commands.** The runner edits files in place and inherits your environment. It does not isolate test side effects. Stop other writers and choose an unused output path.

```sh
matis mutations run -f . --target pricing --output pricing.jsonl
```

Expect progress on stderr, a JSON summary on stdout, one result per line in `pricing.jsonl` and command logs in `pricing.jsonl.logs/`. A rerun can overwrite these files. Non-interactive runs require `--target`.

For a `survived` comparison, test the equality case. For `killed`, check the log for an assertion failure rather than a build error. Review `timeout` and `error` records separately. A successful process exit does not mean all mutations died.

If a mutation appears in `matis mutations -f .` but not in `pricing.jsonl`, check its path against the `pricing` target's `sources`. The CLI skips unmatched paths before it generates mutations for the run. It does not write `unmapped` records for them.

Matis restores the edited bytes after each mutation. After an interruption, inspect the working tree before continuing. Never discard unrelated changes. See the [runner contract](../matis-rust/MUTATION_RUNNER.md) for recovery limits and target selection.
