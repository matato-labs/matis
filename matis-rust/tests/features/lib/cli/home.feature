@cli @fast
Feature: Home directory expansion
  Scenario Outline: Resolve a named account
    Given CLI paths use the current account name
    When CLI expands the path ~USER<input>
    Then CLI resolves the account home<suffix>

    Examples:
      | input | suffix |
      |       |        |
      | /sub  | /sub   |
      | //sub | /sub   |

  Scenario: A nonexistent account has no home
    When CLI expands the path ~matis_nonexistent_user_4bcf8e7a
    Then CLI reports an unknown home directory
