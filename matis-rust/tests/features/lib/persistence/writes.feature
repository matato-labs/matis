@persistence
Feature: Batched graph storage
  Scenario: Every graph table fits the portable SQLite bind limit
    When graph storage prepares full batches for every graph table
    Then each graph storage batch needs at most 999 SQLite bindings

  Scenario: Replacing a detailed graph changes only the revision
    Given a storage artifact with 200 files and 200 detailed symbols
    When graph storage saves the artifact
    Then graph storage retains ordered details including nulls
    When graph storage saves the same artifact again
    Then graph storage changes only the revision without duplicating rows

  Scenario: Read more symbols than fit in a single SQLite query
    Given a storage artifact with 1001 symbols
    When graph storage saves the artifact
    Then graph storage returns all 1001 symbols and the first 31 diagnostics in order

  Scenario: A parent can arrive in a later batch than its children
    Given a storage artifact with 200 symbols
    And the storage artifact lists the file last
    When graph storage saves the artifact
    And graph storage saves the same artifact again
    Then graph storage retains the parent link and the original node order

  Scenario: Candidate file links follow paths rather than insertion order
    Given a storage artifact with Rust and Python mutation candidates
    When graph storage saves the artifact
    Then graph storage keeps candidate columns and payloads linked to their files

  Scenario Outline: Roll back a late failure in <field>
    Given a stored Coffee graph
    And graph storage can reject or ignore diagnostics
    And a storage artifact with 200 symbols
    And the storage artifact sets <field> to <value>
    When graph storage attempts both replacement and registration
    Then both graph writes report status 500 with "<error>"
    And the stored Coffee graph and registration remain unchanged

    Examples:
      | field                               | value       | error                                    |
      | /mutationCandidates/199/id          | candidate:0 | UNIQUE constraint failed                 |
      | /nodes/200/stableKey                | symbol:0    | UNIQUE constraint failed                 |
      | /diagnostics/199/message            | ignored     | None of the records are inserted         |
      | /diagnostics/180../message          | ignored     | None of the records are inserted         |
      | /diagnostics/199/message            | rejected    | diagnostic rejected                      |
      | /edges/199/targetStableKey          | missing     | FOREIGN KEY constraint failed            |
      | /nodes/200/parentStableKey          | missing     | FOREIGN KEY constraint failed            |
      | /nodes/200/properties/decorators/1  | 42          | Graph decorators must contain strings    |
      | /diagnostics/199/message            | null        | Missing or invalid graph field: message  |

  @manual
  Scenario: Measure repeated writes of a large graph
    Given a storage artifact with 2000 symbols
    When graph storage saves the artifact
    And graph storage times 7 replacements
    Then each timed graph write stores 2001 nodes and 2000 edges
