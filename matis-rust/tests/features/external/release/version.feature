@release
Feature: Choose a stable version for a release
  Scenario Outline: Publish a build without reusing another commit's version
    Given the manifest declares version <base>
    And the previous release tags are <tags>
    And the build commit has tag <current>
    When the release job selects a version
    Then the release version is <version>

    Examples:
      | base  | tags                            | current | version |
      | 0.1.0 | none                            | none    | 0.1.0   |
      | 0.1.0 | v0.1.9 v0.1.10 v2.0.0-rc.1 other | none    | 0.1.11  |
      | 0.2.0 | v0.1.9                          | none    | 0.2.0   |
      | 1.0.0 | v0.1.9                          | none    | 1.0.0   |
      | 0.1.0 | v0.1.3                          | v0.1.2  | 0.1.2   |

  Scenario Outline: Reject a manifest version that is not stable major.minor.patch
    Given the manifest declares version <base>
    When the release job selects a version
    Then the release job rejects the version format

    Examples:
      | base       |
      | v1.0.0     |
      | 1.0        |
      | 01.0.0     |
      | 1.0.0-beta |

  Scenario: An older build must not supersede a newer stable release
    Given the manifest declares version 0.1.0
    And the previous release tags are v0.1.1
    And the build commit has tag none
    And a later commit has a release candidate
    When the release job checks for a newer stable tag
    Then there is no newer stable tag
    When the later commit is released as v0.1.2
    And the release job checks for a newer stable tag
    Then the newer stable tag is v0.1.2
    When the release job switches to the later commit
    And the release job checks for a newer stable tag
    Then there is no newer stable tag

  Scenario: Stamp only Matis, not a dependency with the same version
    Given the manifest declares version 0.1.0
    And the lockfile includes Matis and another package at 0.1.0
    When the release job stamps version 0.1.1
    Then both files use 0.1.1 for Matis and 0.1.0 for the dependency

  Scenario: A missing lockfile package prevents a partial update
    Given the manifest declares version 0.1.0
    And the lockfile has no packages
    When the release job stamps version 0.1.1
    Then the release job reports a missing lockfile package and leaves the manifest unchanged
