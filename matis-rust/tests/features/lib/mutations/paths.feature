@mutations @unix @fast
Feature: Resolve mutation roots without requiring an existing destination
  Scenario Outline: Resolve <path> through a missing or circular link
    Given a mutation root link <link> pointing to <target>
    When the mutation root <path> is resolved
    Then the resolved mutation root ends at <result>

    Examples:
      | link | target       | path    | result |
      | link | absent/child | link/.. | absent |
      | loop | loop         | loop    | loop   |
