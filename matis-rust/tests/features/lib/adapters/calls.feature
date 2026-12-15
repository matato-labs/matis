@adapters @fast
Feature: Callable selection by argument shape and type

  Scenario: the Java adapter rejects the boolean argument for the second parameter
    Given the metric adapter receives java source
      """
      class A { void f(int x, String y) { f(1, true); } }
      """
    When the adapter indexes callable syntax
    Then the Java adapter rejects the boolean argument for the second parameter

  Scenario: the Kotlin adapter preserves named argument order, defaults and nested spread shape
    Given the metric adapter receives kotlin source
      """
      fun f(x: Int, y: String = "a") { f(y = "b", x = 1); f(*xs) }
      """
    When the adapter indexes callable syntax
    Then the Kotlin adapter preserves named argument order, defaults and nested spread shape

  Scenario: the adapter requires exactly one assignment for the required input
    Given the metric adapter receives java source
      """
      class A { void f() { f(1); } }
      """
    When the adapter indexes callable syntax
    Then the adapter requires exactly one assignment for the required input

  Scenario: the Kotlin adapter cannot prove a non-nullable String
    Given the metric adapter receives kotlin source
      """
      fun f(x: String?) {}
      """
    When the adapter indexes callable syntax
    Then the Kotlin adapter cannot prove a non-nullable String

  Scenario Outline: Reject only proven type conflicts
    Given the adapter compares <actual> with a <parameter> parameter
    When the adapter checks <language> type compatibility
    Then the adapter reports `<conflict>`

    Examples:
      | language | actual | parameter | conflict |
      | java | String | int | true |
      | java | int | long | false |
      | java | String | Object | false |
      | kotlin | Int | Long | false |
      | kotlin | Long | Int | true |
      | kotlin | unknown | String | false |

  Scenario: Arity, defaults and privacy constrain clause selection
    Given the metric adapter receives elixir source
      """
      defmodule A do
       def run(x, y \\ 1), do: x+y
       def run(:ok, y), do: y
       defp hidden(x), do: x
       run(1)
       run(1, 2)
       A.hidden(1)
      end
      """
    When the Elixir adapter indexes function clauses
    Then the Elixir adapter selects 1 clause for "run(1)"
    And the Elixir adapter selects 2 clauses for "run(1, 2)"
    And the Elixir adapter selects 0 clauses for "A.hidden(1)"

  Scenario: Different owners prevent a shared clause identity
    Given the metric adapter receives elixir source
      """
      defmodule A do
       def run(x), do: x
      end
      defmodule B do
       def run(x), do: x
       run(1)
      end
      """
    When the Elixir adapter indexes function clauses
    Then the Elixir adapter selects 0 clauses for "run(1)"
