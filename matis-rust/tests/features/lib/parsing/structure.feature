@parsing @fast
Feature: Declaration identity and structure

  Scenario: Kotlin queries recognize callbacks and companion objects
    Given the Kotlin structure includes declarations, companions and anonymous callbacks
    When the structure parser extracts declarations from syntax alone
    Then the Kotlin structure keeps declaration kinds, companion names and callback signatures

  Scenario Outline: Resolve incomplete native Kotlin function names
    Given the parser receives kotlin source
      """
      @Trace internal interface Reader {}
      private fun <generic> String.brew(value: T): T = value
      """
    And the Kotlin structure has a native <name> name
    When the Kotlin structure reconciles the interface and extension with native metadata
    Then the Kotlin structure restores the interface and extension names without mutating native metadata

    Examples:
      | name   | generic |
      | absent | <T>     |
      | empty  | <T>     |
      | legacy | <T>     |

  Scenario Outline: Interface classification is independent of native identity
    Given the parser receives kotlin source
      """
      <declaration>
      """
    And the Kotlin structure has a native <native> name
    When the Kotlin structure merges a native class with interface syntax
    Then the Kotlin structure reports only interfaces with native name <expected>

    Examples:
      | declaration                         | native | expected |
      | interface <T> {}                    | legacy | legacy   |
      | interface : Base {}                 | absent | absent   |
      | interface : Base {}                 | empty  | absent   |
      | interface : Base {}                 | legacy | legacy   |
      | @Trace internal interface Reader {} | absent | absent   |
      | @Trace internal interface Reader {} | empty  | absent   |
      | @Trace internal interface Reader {} | legacy | legacy   |

  Scenario: Multiple captures of one declaration
    Given the parser receives java source
      """
      @Trace public class First {} class Second {}
      """
    When the structure parser revises the first class with named and unnamed captures
    Then the structure parser keeps the first position and signature but takes the last explicit name and kind

  Scenario: Large files preserve source order
    Given the structure parser receives 5000 JavaScript functions
    When the structure parser collects JavaScript declarations
    Then the structure parser keeps 5000 declarations from f0 to f4999 in strict source order

  Scenario: Flattening does not duplicate nested declarations
    Given the parser receives python source
      """
      class Outer:
       def method(self):
        def nested():
         pass
      """
    When the structure parser flattens nested Python declarations
    Then the structure parser copies metadata but not descendants and leaves the original tree intact

  Scenario: Same declaration retains native metadata
    Given the parser receives java source
      """
      @Trace public class Declared {}
      """
    When the structure parser normalizes an unchanged Java declaration
    Then the structure parser corrects the name without rebuilding native metadata

  Scenario: Decorated definition changes the declaration boundary
    Given the parser receives python source
      """
      @decorate
      def run():
       pass
      """
    When the structure parser unwraps a decorated Python definition
    Then the structure parser rebuilds the signature and span while retaining the decorator
