# Offline dependency graph

Run `matis graph html -f . --open` from a project folder. Matis analyzes the current files, writes `matis.graph.html` in the working directory and opens it in your default browser. Omit `--open` to write the file only. Use `-o /path/to/graph.html` to choose another output file. The parent directory must exist. A successful export replaces the output file.

Fresh exports do not need SQLite. To use a saved graph instead:

```sh
matis-migrate                 # Before first use or after a schema upgrade
matis index -f .              # Create or replace the saved graph
matis graph html --saved -f . -o saved.html
```

`--saved` selects the nearest indexed project containing the folder. To select a saved project by name or ID, use `matis graph --project NAME html`. Add `--revision REVISION` before `html` to require a specific saved graph revision. Neither option refreshes the index. Run `matis index` again after source changes to refresh saved data.

Open the HTML file directly in a browser with JavaScript enabled. No server, network connection or extension is required. The file contains repository-relative paths, names, locations, measurements and relationships. Treat it as project data when sharing. It does not embed full source files, mutation edits or database credentials.

For JSON output and verified source excerpts, [query the saved graph](graph-queries.md).

## Navigation

Select a card or a search result to inspect connections and measurements. Choose **Explore folder** or **Explore file** to drill down. Breadcrumbs include intermediate directories even when a card combines single-child folders. Drag the canvas to pan, use the wheel or zoom controls, and choose **Fit graph** to reset the view. **All items** or Escape returns to the list.

Arrows point from a user of a dependency to that dependency. The inspector shows relationship counts. Arrows share routes through the gaps between cards. Select a card to highlight its connections. Dashed cards show outgoing dependencies outside the current scope. Open a dashed card to navigate there. Unconnected items remain visible. Missing edges do not prove that code is unused.

The viewer hides conventional test files and excludes unresolved targets. Dependency measurements use the full graph, including tests and type-only dependencies. A file's total weighted complexity covers measured functions and methods only. Use `matis report` for repository-wide measurements and `matis check` to enforce limits.
