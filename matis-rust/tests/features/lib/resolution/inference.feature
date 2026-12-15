@resolution @fast
Feature: Safe receiver type inference
  Scenario Outline: An absent receiver allows fallback but an unsafe binding rejects it
    Given receiver analysis reads python source
      """
      class Thing:
       def run(self): pass
      def f(x: Thing):
       x.run()
       unknown.run()
       missing = factory()
       missing.run()
      """
    When receiver analysis infers the type for <receiver>.run()
    Then receiver inference returns <result>

    Examples:
      | receiver | result |
      | x        | Thing  |
      | unknown  | absent |
      | missing  | unsafe |

  Scenario: A declared receiver resolves a unique instance method
    Given receiver analysis reads python source
      """
      class Thing:
       def run(self): pass
      def f(x: Thing):
       x.run()
       unknown.run()
       missing = factory()
       missing.run()
      """
    When receiver analysis infers the type for x.run()
    Then receiver resolution finds one run method on x

  Scenario: A conditional assignment cannot establish a type
    Given receiver analysis reads python source
      """
      class Thing:
       def run(self): pass
      def f():
       if flag:
        x = Thing()
       x.run()
      """
    When receiver analysis infers the type for x.run()
    Then receiver inference returns unsafe

  Scenario: A later assignment cannot establish a type
    Given receiver analysis reads python source
      """
      class Thing:
       def run(self): pass
      def f():
       x.run()
       x = Thing()
      """
    When receiver analysis infers the type for x.run()
    Then receiver inference returns unsafe

  Scenario: A conditional annotation cannot establish a type
    Given receiver analysis reads python source
      """
      class Thing:
       def run(self): pass
      def f():
       if flag:
        x: Thing
       x.run()
      """
    When receiver analysis infers the type for x.run()
    Then receiver inference returns unsafe

  Scenario Outline: Explicit annotations require a matching initializer
    Given receiver analysis initializes Python x annotated Thing with <initializer>
    When receiver analysis infers the type for x.run()
    Then receiver inference returns <result>

    Examples:
      | initializer | result |
      | Thing()     | Thing  |
      | Other()     | unsafe |
      | factory()   | unsafe |
      | None        | unsafe |

  Scenario: Declared bindings take precedence but reassignment still blocks inference
    Given receiver analysis reads python source
      """
      class Thing:
       def run(self): pass
      def f(x: Thing):
       x = Thing()
       x.run()
      """
    When receiver analysis infers the type for x.run()
    Then receiver inference returns unsafe
    And receiver lookup prefers the declared binding of x over the inferred one

  Scenario: A field chain uses its unique member type
    Given receiver analysis reads python source
      """
      class Thing:
       def run(self): pass
      class Host:
       dep: Thing
      def f(host: Host):
       host.dep.run()
      """
    When receiver analysis infers the type for host.dep.run()
    Then receiver inference returns Thing

  Scenario: Trusted constructor injection is not reassignment
    Given receiver analysis reads java source
      """
      class Thing { void run() {} } class Host { Thing dep; Host(Thing input) { this.dep = input; } void f() { dep.run(); } }
      """
    When receiver analysis infers the type for dep.run()
    Then receiver inference returns Thing

  Scenario: Prototype replacement invalidates instance identity
    Given receiver analysis reads typescript source
      """
      class Thing { run() {} } function f() { const x = new Thing(); x.run(); Thing.prototype.run = other; }
      """
    When receiver analysis infers the type for x.run()
    Then receiver inference returns unsafe
