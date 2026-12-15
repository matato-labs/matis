@resolution @fast
Feature: Syntax lookup for dependency resolution
  Scenario: Cloning does not force parsing
    Given resolution syntax has a sample for every supported grammar
    When resolution syntax clones every unparsed sample
    Then resolution syntax shares lazy trees, indexes and root handles across clones

  Scenario: Clones reuse declarations
    Given resolution syntax reads this Python source
      """
      import sys
      def f(value):
       return value
      service.run = f
      """
    When resolution syntax loads the Python source
    Then resolution syntax: declarations and imports share their cache with written members

  Scenario: Scope filtering precedes node restoration
    Given resolution syntax reads 500 functions with a value parameter
    When resolution syntax loads the Python source
    Then resolution syntax: shadowing restores only the two nodes in the last function and none for misses

  Scenario: Class lookup excludes unrelated function parameters
    Given resolution syntax reads 500 functions with a value parameter
    And resolution syntax also sees a Target class declaring value first
    When resolution syntax indexes parsed Python declarations
    Then resolution syntax: class rebinding restores one matching node and none for missing names

  Scenario: Ranges include malformed code
    Given resolution syntax reads this Python source
      """
      def first(x):
       return x
      def broken(:
       return f()
      """
    When resolution syntax loads the Python source
    Then resolution syntax: every bounded traversal matches the full traversal including empty ranges

  Scenario: Decoding preserves exact lookup
    Given resolution syntax reads a Python string with an invalid byte
    When resolution syntax loads the Python source
    Then resolution syntax: invalid bytes become replacement characters and only the exact identifier span matches

  Scenario: Duplicate spans keep distinct identities
    Given resolution syntax reads a single Python identifier
    When resolution syntax loads the Python source
    Then resolution syntax: the root handle survives cloning while exact lookup prefers the identifier

  Scenario: Same-line imports require source evidence
    Given resolution syntax reads this Python source
      """
      import first; import second
      """
    When resolution syntax loads the Python source
    Then resolution syntax: only matching source selects a same-line import and missing lines restore no nodes

  Scenario: Nested functions limit parameter visibility
    Given resolution syntax reads this Python source
      """
      def outer():
       def inner(value):
        return value
      """
    When resolution syntax loads the Python source
    Then resolution syntax: the inner function has a function parent and half-open parameter visibility

  Scenario: Whitespace does not change the member name
    Given resolution syntax reads this Python source
      """
      service . run = replacement
      """
    When resolution syntax loads the Python source
    Then resolution syntax: the write rebinds service.run but not service.runner

  Scenario: Patterns exclude type and member names
    Given resolution syntax reads this Python source
      """
      def f(x: int, y=1):
       a.b = 1
      """
    When resolution syntax loads the Python source
    Then resolution syntax: only x and y bind names and the attribute binds none
