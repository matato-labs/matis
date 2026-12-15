@cli @fast
Feature: Selection of mutation targets
  Background:
    Given CLI mutation targets z and a are configured

  Scenario Outline: Run each selected target once
    When CLI selects mutation targets '<selection>'
    Then CLI runs mutation targets in order <order>

    Examples:
      | selection | order |
      | a,z,a     | a,z   |
      | all       | z,a   |

  Scenario Outline: Reject incomplete, mixed or unknown selections
    When CLI selects mutation targets '<selection>'
    Then CLI rejects the target list

    Examples:
      | selection |
      |           |
      | a,        |
      | all,a     |
      | missing   |
