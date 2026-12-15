@mutations @serial
Feature: Mutation locks belong to the runner
  Scenario: Inherited descriptors do not prolong or cancel a project lock
    Given a mutation runner with inherited project lock descriptors
    When a replacement mutation runner starts before the inherited descriptors close
    Then the mutation project unlocks when the replacement runner exits
