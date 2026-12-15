@persistence
Feature: Upgrading saved graph databases
  Scenario Outline: Adopt Alembic revision <revision> without replaying it
    Given a graph database at Alembic revision <revision>
    When the graph database is upgraded
    Then the graph database retains every legacy row
    And graph migration history is complete
    When the graph database is upgraded again
    Then graph rows and migration timestamps have not changed

    Examples:
      | revision |
      | 1        |
      | 2        |
      | 3        |
      | 4        |
      | 5        |
      | 6        |

  Scenario: Initialize an empty database only once
    Given a fresh graph database
    When the graph database is upgraded
    And the graph database is upgraded again
    Then graph rows and migration timestamps have not changed
    And graph migration history is complete

  Scenario: A writer releases its lock before migration times out
    Given a graph database at Alembic revision 1
    When graph migration starts behind a writer that releases its lock
    Then graph migration waits for the writer
    And graph migration history is complete

  Scenario: A migration timeout leaves the connection usable
    Given a graph database at Alembic revision 1
    When a graph writer holds the lock past the migration deadline
    Then graph migration reports the timeout
    And the original graph schema and rows remain intact
    When graph migration retries on the same connection
    Then graph migration history is complete

  Scenario: A conflicting table prevents partial adoption
    Given a graph database at Alembic revision 1
    And a conflicting graph edges table
    When the graph database upgrade fails
    Then the original graph schema and rows remain intact
    When the graph edges conflict is removed
    And the graph database is upgraded
    Then graph migration history is complete

  Scenario Outline: Reject <kind> Alembic history
    Given a graph database with <kind> Alembic history
    When the graph database upgrade fails
    Then graph migration reports "<message>" without adopting the database

    Examples:
      | kind     | message          |
      | unknown  | Unknown Alembic  |
      | multiple | Multiple Alembic |

  Scenario Outline: Reject unknown or premature SeaORM revisions
    Given a graph database at Alembic revision 1
    And graph migration history records "<version>"
    When the graph database upgrade fails
    Then the original graph migration histories remain intact

    Examples:
      | version                  |
      | unknown                  |
      | 0005_mutation_candidates |

  Scenario: Read legacy metrics without upgrading the database
    Given a graph database at Alembic revision 5
    When graph navigation and reports read legacy metrics
    Then graph metrics omit the newer nested try count and retain legacy values
    And the graph database remains at revision five
