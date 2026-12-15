@cli @fast
Feature: Graph output
  Scenario: Unresolved references retain stable identity
    Given CLI graph data contains an external node x
    When CLI projects the graph for display
    Then CLI labels x unresolved without changing its key or the input
