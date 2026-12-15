@pipeline
Feature: Navigation budgets count distinct calls, not repeated visits
  Background:
    Given the navigation graph has three calls from a to b, one from a to c and one from b to d

  Scenario: An exact budget reaches the target
    When navigation searches both ways from a to d with 4 nodes and 5 edges
    Then navigation finds a through b to d without truncation
    And navigation returns exactly 5 edges

  Scenario Outline: An exhausted budget leaves the path unknown
    When navigation searches both ways from a to d with <nodes> nodes and <edges> edges
    Then navigation cannot determine the path because of <limit>
    And navigation returns exactly <count> <items>

    Examples:
      | nodes | edges | limit    | count | items |
      | 4     | 4     | maxEdges | 4     | edges |
      | 3     | 5     | maxNodes | 3     | nodes |
