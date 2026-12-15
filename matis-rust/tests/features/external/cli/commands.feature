@cli
Feature: Command output
  Scenario Outline: Request help without a valid project or complete arguments
    When CLI executes matis <args>
    Then CLI prints help containing <usage> on standard output

    Examples:
      | args                        | usage                   |
      | --help                      | Usage:                  |
      | mutations run --help        | Usage:                  |
      | graph source --help         | Usage:                  |
      | graph find --limit 0 --help | Usage: matis graph find |

  Scenario: Listing mutation rules bypasses the filesystem and database
    When CLI executes matis mutations --folder /does-not-exist --rules --saved
    Then CLI prints a JSON list of available mutation rules

  Scenario: Offline reports use saved facts when the source disappears
    Given CLI has a project where brew calls roast
    When CLI exports a live offline graph
    And CLI deletes brew.py and exports the saved graph
    Then CLI exports identical graphs with calls and metrics but no source text

  @unix
  Scenario: Escape embedded script delimiters
    Given CLI has a test file and a path containing a closing script tag
    When CLI exports the project to a custom HTML path
    Then CLI escapes the path and omits the test file
