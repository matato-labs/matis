@cli
Feature: Executable diagnostics
  Scenario Outline: Syntax and option errors include help
    When CLI executes matis <args>
    Then CLI exits with usage status and suggests help for <diagnostic>

    Examples:
      | args                                    | diagnostic             |
      | graph find brew --limit bad --bogus     | error:                 |
      | graph context brew --depth 2 --depth=-1 | -1 is not in the range |
      | report --format a[newline]b             | --format               |
      | graph find brew --limit a'b             | --limit                |

  Scenario Outline: Syntax fails before opening a database
    When CLI executes <command>
    Then CLI exits with usage status and only standard error

    Examples:
      | command                                      |
      | matis                                        |
      | matis check --format xml                     |
      | matis graph find brew --limit 0              |
      | matis graph context brew --relations INVALID |

  Scenario: Reading a graph never initializes storage
    Given CLI graph database is under an absent directory
    When CLI reads the graph overview
    Then CLI reports a database connection failure without creating the directory

  Scenario: Unreadable project configuration
    Given CLI project path names a regular file
    When CLI checks that file as a project
    Then CLI identifies the unreadable configuration path
