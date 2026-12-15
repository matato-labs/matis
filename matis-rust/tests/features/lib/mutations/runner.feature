@mutations @serial
Feature: Execute mutation edits independently and preserve project files
  Background:
    Given a mutation project with a UTF-8 comparison and CRLF lines

  Scenario: Flush results before the next edit and replace them on rerun
    Given the mutation command prints the edited source and checks the previous result was flushed
    When the mutation runner applies 2 edits to results
    Then the mutation runner counts 2 killed
    And the mutation runner leaves the original source bytes intact
    And the mutation runner records both edits independently with logs and restoration progress
    When the mutation runner repeats one edit with a new command
    Then the mutation runner counts 1 survived
    And the mutation runner replaces previous results and logs

  Scenario: Run the target in its configured directory
    Given the mutation target runs in the tests subdirectory
    When the mutation runner applies 1 edit to results
    Then the mutation runner counts 1 survived

  Scenario: Distinguish an unavailable command from a killed mutation
    Given the mutation target runs in the tests subdirectory
    And the mutation target command is missing
    When the mutation runner applies 1 edit to results
    Then the mutation runner counts 1 error
    And the mutation target error names the missing executable

  Scenario Outline: Reject stale source metadata
    Given the mutation manifest overrides <change>
    When the mutation runner applies 1 edit to results
    Then the mutation runner counts 1 error
    And the mutation runner records an error starting with Stale mutation source:
    And the mutation runner leaves the original source bytes intact

    Examples:
      | change                                |
      | {"sourceHash":"wrong"}                |
      | {"originalBytes":"Pw=="}              |
      | {"span":{"startByte":-1,"endByte":1}} |
      | {"span":{"startByte":0,"endByte":0}}  |

  Scenario: Report an edit without applicable commands
    Given the mutation project has no targets
    When the mutation runner applies 1 edit to results
    Then the mutation runner counts 1 unmapped

  Scenario Outline: Execute both targets even if one fails
    Given the mutation project has a <behavior> target and a missing command
    When the mutation runner applies 1 edit to results
    Then the mutation runner counts 1 <combined>
    And the mutation runner records <first> followed by error
    And the mutation runner leaves the original source bytes intact

    Examples:
      | behavior  | first    | combined |
      | surviving | survived | error    |
      | killing   | killed   | killed   |

  Scenario Outline: Never use a project input as the results file
    Given the mutation project has previous results and a configuration file
    When the mutation runner applies 1 edit to <file>
    Then the mutation runner refuses to start the campaign
    And the mutation runner preserves previous results and configuration
    And the mutation runner leaves the original source bytes intact

    Examples:
      | file       |
      | source.rs  |
      | matis.json |

  Scenario: Check the log directory before replacing previous results
    Given the mutation project has previous results and a configuration file
    And a file blocks creation of the mutation log directory
    When the mutation runner applies 1 edit to results
    Then the mutation runner refuses to start the campaign
    And the mutation runner preserves previous results and configuration
    And the mutation runner leaves the original source bytes intact

  Scenario Outline: Require a working directory inside the project
    Given the mutation project has previous results and a configuration file
    When the mutation runner validates working directory <cwd>
    Then the mutation working directory is rejected
    And the mutation runner preserves previous results and configuration
    And the mutation runner leaves the original source bytes intact

    Examples:
      | cwd     |
      | missing |
      | ..      |

  @unix
  Scenario: Reject symbolic links at either log level
    Given the mutation project links to an external source and log directory
    When the mutation runner applies 1 edit to results
    Then the mutation runner refuses to start the campaign
    When the mutation runner retries with only the log file symlinked
    Then the mutation runner counts 1 error
    And the mutation runner preserves the external log

  @unix
  Scenario Outline: Reject unsafe manifest paths before editing
    Given the mutation project links to an external source and log directory
    And the mutation manifest uses source path <path>
    When the mutation runner applies 1 edit to results
    Then the mutation runner refuses to start the campaign
    When the mutation runner retries with only the log file symlinked
    Then the mutation runner counts 1 error
    And the mutation runner records an error starting with Unsafe mutation path:
    And the mutation runner leaves the original source bytes intact

    Examples:
      | path                |
      | absolute            |
      | nested/../source.rs |
      | link.rs             |

  Scenario: Recover from interrupted progress and retry with the same runner
    When the mutation progress callback panics as a target starts
    Then the mutation runner counts 1 survived
    And the mutation runner leaves the original source bytes intact

  Scenario: Do not start a second edit when restoration fails
    Given the mutation command replaces the source with a directory
    When the mutation runner applies 2 edits to results
    Then the mutation runner aborts after the first command without publishing results

  Scenario: Isolate a target from cached baseline bytecode
    Given the mutation target checks its bytecode cache settings
    When the mutation runner applies 1 edit to results
    Then the mutation runner counts 1 survived
    And the mutation target's temporary cache is removed
