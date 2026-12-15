@viewer
Feature: Explore an offline dependency graph
  Scenario: Collapse a single-child directory without losing navigation or edge counts
    Given the viewer has a cart that imports a price file and calls its price function twice
    When I open the repository overview
    Then the compact folder preserves the full cart path
    And the overview combines imports and calls in the same direction

  Scenario: Follow only outgoing links at the current level
    Given the viewer has a cart that imports a price file and calls its price function twice
    When I open the orders folder
    Then I see the disconnected file and one external dependency but no outside callers
    When I open the cart file
    Then I see only the total function and its two calls to price
    When I open the disconnected file
    Then the viewer shows no items or links

  Scenario: Keep a shared dependency at its first rank
    Given a diagram with a shared dependency, a cycle and an isolated node
    When the viewer arranges the diagram
    Then the shared dependency, cycle and isolated node have stable positions

  Scenario: Draw arrows around intervening cards
    Given a diagram with three rows of dependencies
    When the viewer arranges the diagram
    Then the arrows share gap midpoints and enter cards from above or the left

  Scenario Outline: Distinguish zero nested try blocks from an unavailable count
    Given the analyzer reports <count> nested try blocks
    When the viewer prepares the measurements
    Then the nested try/catch row is <display>

    Examples:
      | count   | display |
      | 2       | 2       |
      | 0       | 0       |
      | unknown | absent  |
