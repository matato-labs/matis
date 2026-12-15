@persistence
Feature: Durable repositories and read-only graph navigation
  Scenario: Replace graph facts as one transaction
    Given a stored Coffee graph
    Then stored Coffee resolves without case sensitivity and retains normalized facts
    When graph storage receives a replacement with an unknown parent
    Then the stored Coffee graph and registration remain unchanged
    When graph storage replaces Coffee with empty collections
    Then stored Coffee has a new revision without stale facts

  Scenario: Stable keys belong to a single repository
    Given a stored Coffee graph
    And a stored Tea graph with the same stable keys
    When graph storage replaces Coffee with an empty object
    Then stored Coffee has a new revision without stale facts
    And stored Tea keeps its facts and revision

  Scenario: Wait for a concurrent writer before saving numeric metadata
    Given a stored Coffee graph
    When graph storage saves numeric metadata behind another writer
    Then graph storage waits before committing the numeric name as text

  Scenario: Reject invalid document, mapping, record and field shapes
    Given a stored Coffee graph
    When graph storage receives invalid record shapes for replacement and registration
    Then the stored Coffee graph and registration remain unchanged

  Scenario: Scalar metadata follows the legacy conversion rules
    When graph storage saves numeric and boolean metadata with a string version
    Then stored metadata uses an integer version and text fields
    And graph storage treats falsey repository and property mappings as empty
    And graph storage rejects fractional and nonnumeric versions without changing revision

  Scenario: Database creation resolves links before parent components
    Given a graph database path through a nested directory link
    When graph storage creates a database one level above the link target
    Then graph storage uses the target parent even for a dangling link
    And graph storage refuses a link cycle

  Scenario: Reject malformed graph registrations
    Given an empty graph store
    When graph storage receives malformed collections, cyclic parents and dangling edges
    Then the graph store has no registrations

  Scenario: Navigate a stored revision and verify the source
    Given a stored Coffee graph
    When stored graph navigation opens Coffee at its saved revision
    Then stored graph navigation finds brew and its external call in order
    When the stored Coffee source changes
    Then stored graph navigation detects changed source, stale revisions and missing nodes

  Scenario: Source lines have higher precision than database offsets
    Given a stored Coffee graph
    When stored graph navigation requests a 500 digit start line
    Then the stored source response preserves the exact line and returns no text
    And stored graph navigation rejects overflowing offsets without changing revision

  Scenario: Read-only access never initializes a database
    When stored graph navigation opens absent and empty databases
    Then stored graph navigation leaves them uninitialized

  Scenario: Read snapshots survive replacement
    Given a stored Coffee graph
    And a pinned Coffee reader
    When graph storage replaces Coffee with an empty object
    Then the pinned Coffee reader still sees the original graph
    And a new Coffee reader sees only the replacement
    And the stored graph read session cannot delete repositories

  Scenario: Search names literally and break creation time ties by ID
    Given an empty graph store
    When graph storage registers repositories at the same time with special characters
    Then stored repositories sort by ID and names match literally without case sensitivity
    And stored node search treats special characters literally

  Scenario: Upgrading an artifact does not invent an indexed revision
    Given a legacy graph artifact without a revision
    When graph storage upgrades the legacy artifact
    Then the stored legacy project has no indexed graph or import date

  Scenario: New installations retain schema compatibility
    When graph storage initializes a new schema
    Then the stored schema matches the Python table and index definitions

  Scenario: Candidate reads depend on revision and payload but not report metrics
    Given a stored Coffee graph
    And a stored registration without a graph
    Then stored Coffee candidates match the artifact
    When the stored graph metrics table is removed
    Then stored Coffee reports fail
    And stored Coffee candidates match the artifact
    When the stored candidate payload becomes invalid JSON
    Then the stored candidate read reports a server error
    When the stored graph loses its revision
    Then stored candidate reads require reindexing even after reopening

  Scenario: Limit source excerpts and enforce project containment
    Given a stored source folder with mixed line endings and escaping links
    When stored source access requests only the second line
    Then stored source access respects line endings and rejects unsupported encoding
    And stored source access rejects parent traversal and both live and dangling escapes
