@cli
Feature: Import limits
  Scenario Outline: A fan exclusion affects only findings for the matched file
    Given CLI has Python imports from a to b and c and from b to c
    When CLI checks zero fan and line limits with fan exclusions <patterns>
    Then CLI reports fan counts for <scope> without changing peer counts
    And CLI still reports line counts for all three files and no other findings

    Examples:
      | patterns  | scope        |
      | []        | all files    |
      | ["/b.py"] | only a and c |
      | ["b*.py"] | only a and c |
