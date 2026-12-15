@resolution @fast
Feature: Scope and import lookup
  Scenario: Indexed python imports match the source
    Given resolution reads imports from python
      """
      import first; import second
      def f():
       import nested
      """
    When resolution indexes import locations
    Then resolution agrees with a full walk for exact, unknown and absent imports on and beyond every line

  Scenario: Indexed javascript imports match the source
    Given resolution reads imports from javascript
      """
      import { x } from 'first';
      const y = require('second');
      """
    When resolution indexes import locations
    Then resolution agrees with a full walk for exact, unknown and absent imports on and beyond every line

  Scenario: Indexed rust imports match the source
    Given resolution reads imports from rust
      """
      use first::{x, y};
      mod nested { use second::z; }
      """
    When resolution indexes import locations
    Then resolution agrees with a full walk for exact, unknown and absent imports on and beyond every line

  Scenario: Indexed elixir imports match the source
    Given resolution reads imports from elixir
      """
      alias First
      import Second
      require Third
      """
    When resolution indexes import locations
    Then resolution agrees with a full walk for exact, unknown and absent imports on and beyond every line

  Scenario Outline: The narrowest containing declaration includes exact boundaries
    Given resolution has these declarations
      | key     | name    | parent    | kind     | start | end |
      | outer   | outer   | file:a.py | function | 0     | 100 |
      | inner   | inner   | outer     | function | 20    | 25  |
      | overlap | overlap | outer     | function | 21    | 30  |
    When resolution seeks the owner of a call from <start> to <end>
    Then resolution identifies call owner <owner>

    Examples:
      | start | end | owner |
      | 20    | 25  | inner |
      | 101   | 102 | none  |

  Scenario: A parent cycle does not expose unrelated declarations
    Given resolution has these declarations
      | key       | name  | parent    | kind     | start | end |
      | owner     | owner | cycle     | function | 0     | 10  |
      | cycle     | cycle | owner     | function | 0     | 10  |
      | unrelated | run   | elsewhere | function | 0     | 0   |
      | global    | run   | file:a.py | function | 0     | 0   |
      | local     | run   | owner     | function | 0     | 0   |
    When resolution indexes the declarations
    Then resolution stops after both ancestors and selects local run inside owner and global run outside

  Scenario: Fallback considers functions but not classes
    Given resolution has these declarations
      | key    | name | parent    | kind     | start | end |
      | hidden | run  | elsewhere | function | 0     | 0   |
      | type   | run  | elsewhere | class    | 0     | 0   |
    When resolution indexes the declarations
    Then resolution finds only the hidden function and only with fallback enabled

  Scenario: A visible assignment blocks fallback
    Given resolution sees run reassigned before a call and a hidden run function elsewhere
    When resolution indexes the declarations
    Then resolution does not fall back to the hidden function for the reassigned call
