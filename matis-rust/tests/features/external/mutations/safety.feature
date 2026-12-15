@mutations @serial
Feature: Protect mutation project inputs and hold locks during analysis and restoration
  Background:
    Given a mutation campaign project with a comparison

  Scenario: Run only the selected target and verify saved candidates against current source
    Given two mutation targets cover the same comparison
    When the selected mutation target writes to results
    Then only the selected mutation target runs and restores the source
    When the mutation candidates are saved before the source changes
    Then saved mutation reports and runs reject stale candidates but live runs succeed

  Scenario Outline: Reject source destinations regardless of manifest and target coverage
    Given an unselected mutation source has no candidate
    When the mutation API writes <mapping> results to <file>
    Then the mutation API refuses the output path
    And both mutation source files remain unchanged

    Examples:
      | mapping  | file          |
      | empty    | source.rs     |
      | empty    | unselected.rs |
      | mapped   | source.rs     |
      | mapped   | unselected.rs |
      | unmapped | unselected.rs |

  @unix
  Scenario Outline: Protect ignored files even through a directory alias
    Given mutation analysis ignores the source and an aliased source directory
    When the mutation API writes empty results to <file>
    Then the mutation API refuses the output path
    When the selected mutation target writes to <file>
    Then the mutation command refuses to overwrite a source
    And the ignored mutation source <file> is intact without logs

    Examples:
      | file              |
      | source.rs         |
      | ignored/source.rs |
      | alias/source.rs   |

  Scenario Outline: Exclude overlapping roots in either direction
    Given a nested mutation project
    When a mutation runner holds the <held> project during a competing start
    Then the competing mutation command stops before analysis
    And neither nested mutation project produces results or changes source

    Examples:
      | held   |
      | parent |
      | child  |

  @unix
  Scenario: Refuse a linked results path even without manifests
    Given the mutation results path links to an existing file
    When the mutation API writes empty results to results
    Then the mutation API refuses the output path
    And the mutation results link and destination are preserved

  Scenario Outline: Protect sources even without selected candidates
    Given an unselected mutation source has no candidate
    And mutation project rules are <rules>
    When the selected mutation target writes to <file>
    Then the mutation command refuses to overwrite a source
    And both mutation source files remain unchanged

    Examples:
      | rules   | file          |
      | empty   | source.rs     |
      | empty   | unselected.rs |
      | enabled | source.rs     |
      | enabled | unselected.rs |

  Scenario Outline: Replace hard links without truncating project files
    Given mutation results and logs are hard links to <results> and <log>
    When the mutation API runs twice with the same runner
    Then the mutation rerun preserves source and configuration

    Examples:
      | results    | log        |
      | source.rs  | matis.json |
      | matis.json | source.rs  |

  Scenario: Independent projects can run at the same time
    Given two sibling mutation projects
    And an active mutation command pauses in project first
    When a mutation campaign starts in the sibling project
    Then the sibling mutation campaign completes while the first source is still edited

  Scenario: Block overlapping commands until the original source is restored
    Given an active mutation command pauses in project .
    When the selected mutation target writes to second
    Then the competing mutation command stops before analysis
    And the active mutation project stays locked through restoration
    When the paused mutation command finishes
    Then a new mutation campaign succeeds after restoration
