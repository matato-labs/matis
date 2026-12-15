@cli
Feature: Mutation command options
  @fast
  Scenario: A folder can be named like a help flag
    When CLI parses mutations arguments --folder --help
    Then CLI mutations uses folder --help

  @fast
  Scenario Outline: Help alone does not run mutations
    When CLI parses mutations arguments <args>
    Then CLI mutations does not produce runnable options

    Examples:
      | args      |
      | -- --help |
      | --help    |

  @fast
  Scenario: Listing rules needs no project
    When CLI parses mutations arguments --folder /missing-folder --rules --saved
    Then CLI mutations lists the complete rule registry

  @fast
  Scenario Outline: Preserve the requested path for saved candidates
    When CLI parses mutations arguments <flag> ~/sub/.. --saved
    Then CLI mutations uses folder ~/sub/..
    And CLI mutations reads saved candidates

    Examples:
      | flag     |
      | -f       |
      | --f      |
      | --folder |

  @fast
  Scenario: Explain rule configuration
    When CLI renders detailed mutations help
    Then CLI describes the rule ID list

  Scenario: Compare live and saved mutation reports across a source change
    Given CLI has a multilingual project with ignore files and one enabled arithmetic rule
    When CLI discovers live mutation candidates
    Then CLI finds the same four candidates in the index and full report
    And CLI lists three enabled mutations without creating a database
    When CLI saves the mutation project
    Then CLI saved candidates and both saved reports match live results without changing the source
    When CLI project replaces brew.py
    Then CLI rejects stale candidates but can list two live mutations

  Scenario: Validate project inputs before opening a database
    Given CLI has an empty mutation project
    Then CLI finds no candidates and rejects a missing repository
    When CLI project has a non-UTF8 ignore file
    Then CLI candidate discovery fails
    When CLI project also specifies an unknown mutation rule
    Then CLI reports the unknown rule before reading saved or live candidates
