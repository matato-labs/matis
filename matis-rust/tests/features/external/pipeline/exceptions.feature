@pipeline
Feature: Nested exception handling contributes to weighted complexity
  Scenario: Only nested constructs in the same scope count toward the limit
    Given the pipeline indexes the multilingual exception samples
    When the pipeline checks exception complexity with default limits
    Then the pipeline adds these nested counts to complexity but counts flat and independent handlers as zero
      | file            | count |
      | Exceptions.java | 4     |
      | exceptions.ex   | 5     |
      | exceptions.kt   | 4     |
      | exceptions.py   | 5     |
      | script.js       | 4     |
      | script.ts       | 1     |
      | view.jsx        | 1     |
      | view.tsx        | 1     |
    And the pipeline counts 2 nested exceptions in Elixir function implicit
    And the pipeline counts 0 nested exceptions in Elixir function default_argument
    And the pipeline flags exactly 9 functions with nested exceptions
    And the pipeline omits the nesting metric for ordinary Go and Rust error handling

  Scenario: The default limit prohibits nested try statements
    Given the pipeline has a JSX file with one nested try statement
    When the pipeline checks the JSX folder as JSON
    Then the pipeline reports one nested exception at view.jsx line 1 against a zero limit with rule help

  Scenario: Older configurations inherit the default limit
    Given the pipeline has a JSX file with one nested try statement
    And the pipeline configuration sets only the loop limit
    When the pipeline checks the JSX folder as JSON
    Then the pipeline reports one nested exception at view.jsx line 1 against a zero limit with rule help
    When the pipeline runs check on the JSX folder
    Then the pipeline Markdown check fails with the nesting rule and source location

  Scenario Outline: An inclusive or disabled limit permits one nested try statement
    Given the pipeline has a JSX file with one nested try statement
    And the pipeline nested exception limit is <limit>
    When the pipeline runs check on the JSX folder
    Then the pipeline accepts the JSX folder

    Examples:
      | limit |
      | 1     |
      | null  |

  Scenario: A negative limit prevents validation but not reporting
    Given the pipeline has a JSX file with one nested try statement
    And the pipeline nested exception limit is -1
    When the pipeline runs check on the JSX folder
    Then the pipeline rejects the invalid nesting limit by name
    When the pipeline runs report on the JSX folder
    Then the pipeline Markdown report includes the nesting column
