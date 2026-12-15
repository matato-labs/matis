@resolution @fast
Feature: Connection identity and evidence
  Scenario: Empty input produces no dependencies
    Given resolution starts with an empty repository
    When resolution builds the connection graph
    Then resolution reports no connections or external nodes

  Scenario: Repeated external declarations do not reorder the graph
    Given the resolution graph has Python callable f followed by module z
    When the resolution graph encounters Python callable f again
    Then the resolution graph reuses the callable key and keeps z second

  Scenario: External references and calls share a target
    Given resolution finds a missing import, a base class and two uses of an unknown callable
    When resolution builds the connection graph
    Then resolution emits imports, inheritance, references and calls in order
    And resolution retains import evidence and shares the external callable

  Scenario: The caller owns an internal call
    Given resolution finds caller invoking target in the same file
    When resolution builds the connection graph
    Then resolution connects caller to target without external nodes
