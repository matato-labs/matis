# Matis documentation

Matis analyzes local source files to measure code quality, trace dependencies and check project rules.

## Choose a task

- [Install Matis and run your first check](getting-started.md).
- [Set limits, enforce architecture rules and add a CI check](how-to-use.md).
- [Fix a finding by rule name](check-fixes.md).
- [Explore dependencies in an offline browser](graph.md).
- [Save a graph, trace callers and read source excerpts](graph-queries.md).
- [Check whether tests detect a change](mutation-testing.md).
- [Diagnose missing files, stale results and failed commands](troubleshooting.md).
- [Build and test a change to Matis](development.md).
- [Find the service or repository that owns a change](architecture.md).

## Key terms

A **report** shows measurements. A **finding** identifies a failed check or incomplete analysis.

A **graph** connects nodes such as files and functions. An edge points from a user to its dependency. **Fan-in** counts direct dependents. **Fan-out** counts direct dependencies.

An **index** stores a graph snapshot in SQLite. A **stable key** identifies a node. A **graph revision** identifies the snapshot, not a Git commit.

A **mutation** changes one operation. A **target** maps source paths to a test command.
