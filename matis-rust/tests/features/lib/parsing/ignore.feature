@parsing @fast
Feature: Source ignore pattern semantics

  Scenario Outline: File matches take priority over directory exceptions and brackets can be literal
    Given source ignore patterns are <patterns>
    When source ignore rules inspect <path>
    Then source ignore decision is <decision>

    Examples:
      | patterns         | path   | decision  |
      | a/** !a/ !a/b.py | a/     | ignored   |
      | a/** !a/ !a/b.py | a/b.py | included  |
      | [bad             | [bad   | undecided |
      | [[]a.py          | [a.py  | ignored   |

  Scenario: Reject an empty negation
    Given source ignore patterns are !
    Then source ignore pattern compilation fails

  Scenario: Reject an incomplete escape
    Given source ignore patterns are bad\
    Then source ignore pattern compilation fails

  Scenario: Pathspec operators are not regular expression set operations
    When source ignore rules check every printable ASCII filename against operator classes
    Then source ignore character classes agree with pathspec for ranges, punctuation and negation
