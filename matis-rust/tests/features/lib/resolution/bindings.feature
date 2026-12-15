@resolution @fast
Feature: Declared and inferred receiver bindings
  Scenario: Java distinguishes static fields, instance fields, parameters and inferred locals
    Given receiver analysis reads java source
      """
      class Host { static Thing shared; Thing field; void f(Thing input) { var local = new Thing(); } }
      """
    When receiver analysis collects bindings
    Then receiver bindings satisfy
      | name   | property  |
      | shared | static    |
      | field  | member    |
      | input  | nonmember |
      | local  | inferred  |
      | local  | Thing     |

  Scenario: Kotlin ignores plain constructor parameters
    Given receiver analysis reads kotlin source
      """
      class Host(val field: Thing, plain: Thing) { val local: Thing = Thing()
       fun f(input: Thing) {} }
      """
    When receiver analysis collects bindings
    Then receiver bindings satisfy
      | name   | property  |
      | field  | member    |
      | local  | member    |
      | input  | Thing     |
      | plain  | absent    |

  Scenario: Python infers constructor injection but not later assignments
    Given receiver analysis reads python source
      """
      class Host:
       field: Thing
       def __init__(self, input: Thing):
        self.dep = input
       def f(self):
        self.late = Thing()
      """
    When receiver analysis collects bindings
    Then receiver bindings satisfy
      | name   | property  |
      | field  | member    |
      | dep    | Thing     |
      | dep    | inferred  |
      | dep    | member    |
      | late   | unknown   |

  Scenario: Reassigned constructor parameters cannot supply a type
    Given receiver analysis reads typescript source
      """
      class Host { constructor(input: Thing) { input = other; this.dep = input; } }
      """
    When receiver analysis collects bindings
    Then receiver bindings satisfy
      | name   | property  |
      | dep    | unknown   |

  Scenario: Parameter properties and constructor expressions supply receiver types
    Given receiver analysis reads typescript source
      """
      class Host { static shared: Thing; constructor(public dep: Thing) {} f(input: Thing) { let local = new Thing(); } }
      """
    When receiver analysis collects bindings
    Then receiver bindings satisfy
      | name   | property  |
      | shared | static    |
      | dep    | member    |
      | input  | Thing     |
      | local  | Thing     |

  Scenario: Go pairs names only with individual initializers
    Given receiver analysis reads go source
      """
      package p
      func f(a, b Thing) { x, y := Thing{}, Other{}; u, v := pair() }
      """
    When receiver analysis collects bindings
    Then receiver bindings satisfy
      | name   | property  |
      | a      | Thing     |
      | b      | Thing     |
      | x      | Thing     |
      | y      | Other     |
      | u      | unknown   |
      | v      | unknown   |

  Scenario: Rust ignores destructuring but infers struct literals
    Given receiver analysis reads rust source
      """
      struct Host { field: Thing } fn f(input: Thing) { let local = Thing {}; let (x, y) = pair(); }
      """
    When receiver analysis collects bindings
    Then receiver bindings satisfy
      | name   | property  |
      | field  | member    |
      | local  | Thing     |
      | input  | Thing     |
      | x      | absent    |
      | y      | absent    |

  Scenario: Cached declarations survive a changed extraction policy
    Given receiver analysis reads typescript source
      """
      class Host { constructor(public dep: pkg.Thing) {} f(input: Thing) {} }
      """
    When receiver analysis indexes bindings
    Then receiver lookup on a clone with no adapter preserves every declaration and scope

  Scenario: Lookup excludes unrelated scopes with identical parameter names
    Given receiver analysis reads 500 TypeScript functions with an input parameter
    When receiver analysis indexes bindings
    Then receiver lookup at the last call matches the full index and excludes missing or out-of-scope bindings

  Scenario: Rust type wrappers are removed only when supported
    Given receiver analysis reads rust source
      """
      fn f(a: &'a pkg::Thing<T>, b: (A, B), c: &mut Thing) {}
      """
    When receiver analysis parses source
    Then receiver types retain the qualified generic name but reject tuples, mutable references and missing types

  Scenario Outline: Python type names follow Unicode word rules
    Given receiver analysis reads Python type <name>
    When receiver analysis parses source
    Then receiver type name is <type>

    Examples:
      | name | type    |
      | 变量 | 变量    |
      | á    | unknown |
      | x²   | x²      |
      | a_b  | a_b     |

  Scenario: Assignment targets keep full paths and unpacked names
    Given receiver analysis reads python source
      """
      def f():
       a.b = value
       x, y = pair()
      """
    When receiver analysis parses source
    Then receiver writes include a.b without its components and both unpacked names with the whole pattern
