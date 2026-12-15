@persistence
Feature: Saved folder reports and candidate selection
  Scenario: Reindex only the current sources without changing project identity
    Given a saved folder with a call and a mutation candidate
    When the saved folder source changes to roast
    Then saved folder reads still return the original analysis
    When the saved folder is reindexed
    Then the saved folder contains only roast and no stale calls or candidates
    And saved folder reads match the current sources
    When the saved folder loses its last source
    And the saved folder is reindexed
    Then reopening the saved folder finds only its root hierarchy
    And saved folder reads match the current sources

  Scenario: Reports and candidates require one indexed local project
    Given a saved folder with a call and a mutation candidate
    When a remote registration resembles the saved folder
    Then saved folder reads still return the original analysis
    When a local folder is registered without indexing
    Then both saved folder reads require indexing
    When another registration points to the same saved folder
    Then both saved folder reads reject ambiguous and missing folders
