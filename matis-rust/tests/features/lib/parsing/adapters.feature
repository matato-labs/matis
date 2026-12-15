@parsing @fast
Feature: Language-specific source analysis

  Scenario: The java adapter preserves the public constructor, package, supertypes and method reference
    Given the parser receives java source
      """
      package coffee; class Child extends Base implements Reader { public Child() {} void run() { Runnable f = this::run; new Child(); } }
      """
    When the parser analyzes the source
    Then the java adapter preserves the public constructor, package, supertypes and method reference

  Scenario: The typescript adapter keeps callable interface properties and the handler but omits data properties
    Given the parser receives typescript source
      """
      interface Reader { name: string; read: (n: number) => string; nested: ((n: number) => string); } const handler = (() => work());
      """
    When the parser analyzes the source
    Then the typescript adapter keeps callable interface properties and the handler but omits data properties

  Scenario: The kotlin adapter records the companion, interface, method, import and base types
    Given the parser receives kotlin source
      """
      package coffee
      import coffee.Base
      interface Reader { fun read(): Int }
      class Child : Base(), Reader { companion object {} fun read() = 1 }
      """
    When the parser analyzes the source
    Then the kotlin adapter records the companion, interface, method, import and base types

  Scenario: The go adapter names both functions by assignment position and preserves call order
    Given the parser receives go source
      """
      package coffee
      func run() { first, second := func(){ work() }, func(){ brew() }; first(); second() }
      """
    When the parser analyzes the source
    Then the go adapter names both functions by assignment position and preserves call order

  Scenario: The elixir adapter excludes declaration heads and retains the serialized macro kind
    Given the parser receives elixir source
      """
      defmodule Coffee do
       def brew(x) when is_binary(x), do: x |> prepare |> serve()
       defmacro wrap(x), do: x
      end
      """
    When the parser analyzes the source
    Then the elixir adapter excludes declaration heads and retains the serialized macro kind

  Scenario: The rust adapter imports only external modules and tracks local shadowing in macro arguments
    Given the parser receives rust source
      """
      mod child; mod inline { fn inner() {} } fn main() { println!("{}", { let helper = || 1; helper() }); std::println!("{}", nested!()); }
      """
    When the parser analyzes the source
    Then the rust adapter imports only external modules and tracks local shadowing in macro arguments

  Scenario: The python adapter retains decorator text on each definition and excludes the metaclass
    Given the parser receives python source
      """
      @trace("café")
      @pkg.decorator(
          flag=True,
      )
      class Outer(pkg.Base[T], Other, metaclass=Meta):
          @staticmethod
          @audit
          def run():
              @inner
              def nested(): pass
      """
    When the parser analyzes the source
    Then the python adapter retains decorator text on each definition and excludes the metaclass

  Scenario Outline: Only outer class modifiers contribute to metadata
    Given the parser receives <language> source
      """
      <source>
      """
    When the language adapter reads the outer class modifiers
    Then the language adapter reports only <visibility> and <annotation>

    Examples:
      | language | source                                                                       | visibility | annotation        |
      | java     | @Trace(value = 1) public class Outer { @Inner private void hidden() {} }     | public     | @Trace(value = 1) |
      | java     | @Trace(@Nested) private public class Outer {}                                | public     | @Trace(@Nested)   |
      | kotlin   | @Trace("café")\ninternal class Outer {\n @Inner\n private fun hidden() {}\n} | internal   | @Trace("café")    |
      | kotlin   | @Trace\nprivate internal class Outer {}                                      | internal   | @Trace            |

  Scenario Outline: Header reparsing ignores nested classes, type parameters and metaclasses
    Given the <language> adapter is reading a <kind>
    And the declaration header is <signature>
    When the language adapter resolves inheritance with and without queries
    Then both adapter policies return bases <bases>

    Examples:
      | language   | kind      | signature                                                               | bases                  |
      | python     | class     | class Child(pkg.Base[T], Other, metaclass=Meta):                        | pkg.Base Other         |
      | javascript | class     | class Child extends ns.Base                                             | ns.Base                |
      | jsx        | class     | class Child extends ns.Base {}                                          | none                   |
      | typescript | class     | class Child<T> extends ns.Base<T> implements Reader<T>, Writer          | ns.Base Reader Writer  |
      | tsx        | interface | interface Child<T> extends ns.Reader<T>, Writer                         | ns.Reader Writer       |
      | java       | class     | class Child<T> extends pkg.Base<T> implements Reader<T>, Writer         | pkg.Base Reader Writer |
      | java       | interface | interface Child<T> extends Reader<T>, pkg.Writer                        | Reader pkg.Writer      |
      | kotlin     | class     | class Child<T> : pkg.Base<T>(), Reader<T>                               | pkg.Base Reader        |
      | typescript | class     | class Outer extends Root { method() { class Inner extends Hidden {} } } | Root                   |
      | python     | class     | class Outer(Root):\n class Inner(Hidden): pass                          | Root                   |

  Scenario: Native and supplemental Rust import evidence
    Given the parser receives rust source
      """

      mod child;
      mod child;
      mod inline {}
      """
    When the Rust adapter supplements native imports on lines 2 and 9
    Then the Rust adapter preserves native whitespace and deduplicates only on the same line
