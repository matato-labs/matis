@mutations
Feature: Verify mutation candidates against the current source
  @snapshot
  Scenario: Preserve the candidate and report formats
    Then mutation candidates and Markdown match the coffee snapshots in every language
    And mutation reports match the application and operator snapshots in every language

  Scenario Outline: Reject forged candidate metadata even with mutation disabled
    Given a mutation candidate inside a Python function
    And the mutation candidate has a forged <field>
    When mutation manifests are generated with no rules
    Then mutation manifest generation fails

    Examples:
      | field          |
      | id             |
      | path           |
      | language       |
      | sourceHash     |
      | kind           |
      | operator       |
      | span           |
      | expressionSpan |
      | originalText   |
      | expressionText |
      | callable       |

  Scenario Outline: Recheck the source even with mutation disabled
    Given a mutation candidate inside a Python function
    And the mutation source is <state>
    When mutation manifests are generated with no rules
    Then mutation manifest generation reports <error>

    Examples:
      | state   | error                               |
      | changed | Stale or invalid mutation candidate |
      | missing | Cannot read mutation source         |

  Scenario Outline: Require nonempty canonical project paths
    Given mutation candidates from python expression x = a + b
    And the mutation candidate refers to "<path>"
    When mutation manifests are generated with no rules
    Then mutation manifest generation reports Unsafe mutation path

    Examples:
      | path        |
      | /sample     |
      | ../sample   |
      | a/../sample |
      | ./sample    |
      | a//sample   |
      | sample/     |
      | a/./sample  |
      |             |

  @unix
  Scenario: Follow symlinks before checking containment
    Given mutation candidates from python expression x = a + b
    And the mutation candidate links to an external source
    When mutation manifests are generated with no rules
    Then mutation manifest generation reports Mutation path escapes root

  Scenario: Distinguish invalid candidates from an empty selection
    Given mutation candidates from python expression a + b
    When mutation candidate JSON is validated without rules
    Then mutation candidates require valid records and nested fields but allow extra fields
    And mutation generation accepts an empty list without a source root but not a missing candidate list

  Scenario: Deduplicate edits and ignore unary minus
    Given mutation candidates from python expression x = -a + b
    And the mutation candidates appear twice
    When mutation manifests are generated with all rules
    Then the mutation manifest contains only one subtraction replacement

  Scenario: Prevent a replacement from merging with a decrement operator
    Given mutation candidates from javascript expression const x = a+--b;
    When mutation manifests are generated with addition to subtraction
    Then mutation manifest generation reports Unsafe mutation replacement
