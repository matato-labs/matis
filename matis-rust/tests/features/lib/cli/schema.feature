@cli @fast
Feature: Command discovery and syntax
  Scenario: Command definitions agree
    Given CLI loads its command definitions
    Then CLI command definitions are consistent

  Scenario Outline: Request the version without a subcommand
    When CLI validates command matis <flag>
    Then CLI prints the package version on standard output

    Examples:
      | flag      |
      | --version |
      | -V        |

  Scenario Outline: Discover command usage
    When CLI validates command <command> --help
    Then CLI offers generated help on standard output

    Examples:
      | command              |
      | matis                |
      | matis index          |
      | matis projects       |
      | matis report         |
      | matis check          |
      | matis mutations      |
      | matis mutations run  |
      | matis graph          |
      | matis graph html     |
      | matis graph overview |
      | matis graph find     |
      | matis graph show     |
      | matis graph children |
      | matis graph context  |
      | matis graph path     |
      | matis graph source   |

  Scenario Outline: Reject syntax before validating numeric ranges
    When CLI validates command <command>
    Then CLI reports status 2 and directs the caller to help on standard error

    Examples:
      | command                                                |
      | matis                                                  |
      | matis graph                                            |
      | matis unknown                                          |
      | matis index --folder                                   |
      | matis projects extra                                   |
      | matis check --unknown                                  |
      | matis check --format xml                               |
      | matis graph show                                       |
      | matis graph path from                                  |
      | matis graph find brew --limit bad --bogus              |
      | matis graph find brew --bogus --limit bad              |
      | matis graph path --max-depth bad                       |
      | matis graph overview extra --bogus                     |
      | matis report --format yaml --bogus                     |
      | matis graph context brew --depth bad --direction wrong |

  Scenario Outline: Invalid command names and formats fail safely
    When CLI receives quotes and control characters after <prefix>
    Then CLI rejects every value with a diagnostic containing <marker>

    Examples:
      | prefix                | marker   |
      | matis                 | error:   |
      | matis report --format | --format |
      | matis check --format  | --format |

  Scenario: Help takes precedence over a bad limit
    When CLI validates command matis graph find --limit 0 --help
    Then CLI offers generated help on standard output
    And CLI shows graph find usage
