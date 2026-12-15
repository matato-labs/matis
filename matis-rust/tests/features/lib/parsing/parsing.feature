@parsing @fast
Feature: Source analysis

  Scenario: Decorated subclasses and method calls
    Given the parser receives python source
      """
      @decorate
      class Child(Base[T]):
          def run(self):
              helper()
              self.work()
      """
    When the parser analyzes the source
    Then the parser links the decorated child to Base and distinguishes local and instance calls

  Scenario Outline: Batch parsing preserves order and duplicates
    Given the parser batch contains <paths>
    When the parser analyzes the batch
    Then the parser returns files <paths>

    Examples:
      | paths          |
      | z.py a.py z.py |
      | nothing        |

  Scenario: Do not silently drop unsupported files
    Given the parser batch contains z.py
    And the parser batch includes an unknown grammar
    When the parser analyzes the batch
    Then the parser rejects the batch

  Scenario Outline: Parenthesized callbacks and JSX references
    Given the parser receives <language> source
      """
      const run = ((x) => helper(x));
      const view = <component>;
      """
    When the parser analyzes the source
    Then the parser records a callback function and a qualified component reference

    Examples:
      | language   | component            |
      | javascript | <cards.CoffeeCard /> |
      | tsx        | <cards.CoffeeCard /> |

  Scenario: Only known Rust macros expose payload calls
    Given the parser receives rust source
      """
      fn main() { println!("{}", helper()); custom!(hidden()); }
      """
    When the parser analyzes the source
    Then the parser records calls println! helper custom!
    And the parser locates the bare helper call in the original macro payload

  Scenario: Shadowed standard macros are opaque
    Given the parser receives rust source
      """
      macro_rules! println { ($x:expr) => {} } fn main(){ println!(hidden()); }
      """
    When the parser analyzes the source
    Then the parser does not expose the hidden call

  Scenario: Blank lines count in nested call coordinates
    Given the parser receives python source
      """

      first()

      second(
       third()
      )
      """
    When the parser analyzes the source
    Then the parser records call lines first:2 second:4 third:5

  Scenario: Nested macro coordinates refer to the original source
    Given the parser receives rust source
      """
      fn main() {
       println!(
       "{} {}",
       helper(),
       nested!());
      }
      """
    When the parser analyzes the source
    Then the parser records call lines println!:2 helper:4 nested!:5

  Scenario: Broken syntax produces a diagnostic
    Given the parser receives python source
      """
      def broken(:
       pass
      """
    When the parser analyzes the source
    Then the parser reports a syntax error with a line number

  Scenario: Invalid UTF-8 does not change file identity
    Given the parser receives Python with an invalid UTF-8 comment
    When the parser analyzes the source
    Then the parser hashes the original bytes and locates the call at byte 5

  Scenario Outline: Unsupported grammars fail before parsing
    When the parser attempts unsupported <language> input
    Then the parser refuses the unsupported grammar

    Examples:
      | language |
      | lua      |
      | json     |
      | csv      |
      | c        |
      | cpp      |
      | csharp   |
      | php      |
      | ruby     |

  Scenario: Valid C source still requires a supported grammar
    When the parser attempts unsupported c input
      """
      int main() {}
      """
    Then the parser refuses the unsupported grammar
