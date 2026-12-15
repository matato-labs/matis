@resolution @fast
Feature: Receiver writes and alias cycles
  Scenario Outline: Expanding aliases invalidate the receiver but not every member
    Given receiver analysis sees Python aliases <aliases> with member write <write>
    When receiver analysis infers the type for x.run()
    Then receiver inference returns unsafe
    And receiver write detection for x is true and for x.run is <written>

    Examples:
      | aliases        | write     | written |
      | x = x.field    | none      | false   |
      | x = x.field    | x.field   | true    |
      | x = x.field    | x.b.a     | false   |
      | x = y.a; y = x.b | none    | false   |
      | x = y.a; y = x.b | x.field | false   |
      | x = y.a; y = x.b | x.b.a   | true    |
      | x = x.a; x = x.b | none    | false   |
      | x = x.a; x = x.b | x.field | false   |
      | x = x.a; x = x.b | x.b.a   | true    |

  Scenario: Unrelated cycles do not affect a safe receiver
    Given receiver analysis reads python source
      """
      class Thing:
       def run(self): pass
      def f(x: Thing):
       y = y.field
       y = z.a
       z = y.b
       x.run()
      """
    When receiver analysis infers the type for x.run()
    Then receiver inference returns Thing
    And receiver write detection for x is false and for x.run is false

  Scenario: Replacing an alias does not write the aliased member
    Given receiver analysis reads python source
      """
      class Thing:
       def run(self): pass
      def f(x: Thing):
       alias = x.run
       alias = other
       x.run()
      """
    When receiver analysis infers the type for x.run()
    Then receiver inference returns Thing
    And receiver write detection for x is false and for x.run is false

  Scenario Outline: Later writes invalidate receiver identity
    Given receiver analysis sees a Python call on typed x followed by <statement>
    When receiver analysis infers the type for x.run()
    Then receiver inference returns unsafe

    Examples:
      | statement                    |
      | x = Thing()                  |
      | x.run = other                |
      | alias = x; alias.run = other |
      | Thing.run = other            |
