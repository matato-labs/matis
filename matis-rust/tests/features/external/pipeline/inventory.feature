@pipeline
Feature: Account for every language snapshot
  Scenario: Detect missing or untested reference output
    When I list the checked-in language snapshots
    Then each snapshot belongs to a supported language comparison
