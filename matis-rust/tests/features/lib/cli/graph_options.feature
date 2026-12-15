@cli @fast
Feature: Graph requests before navigation
  Scenario Outline: Interpret decimal limits
    When CLI builds a find request with limit '<text>'
    Then CLI searches for brew with at most <limit> results

    Examples:
      | text               | limit |
      | [space]1_0[space]  | 10    |
      | [tab]+2[newline]   | 2     |
      | １００             | 100   |
      | ٢                  | 2     |
      | 𝟚                  | 2     |
      | 𝟤                  | 2     |
      | 𝟮                  | 2     |
      | 𝟸                  | 2     |
      | [U+0085]١٠[U+00A0] | 10    |

  Scenario Outline: Strip whitespace from each relation
    Given CLI graph relations use whitespace U+<code>
    When CLI requests calls and references with blanks and duplicate calls
    Then CLI requests CALLS and REFERENCES once in order
    When CLI requests only relation whitespace
    Then CLI graph usage explains Choose comma-separated relations

    Examples:
      | code |
      | 001C |
      | 001D |
      | 001E |
      | 001F |
      | 0085 |
      | 00A0 |
      | 2003 |

  Scenario: Invalid integer diagnostics preserve input
    When CLI builds find requests with malformed limits and special characters
    Then CLI graph usage quotes each malformed limit

  Scenario Outline: Bounded overflow includes the canonical number
    When CLI tries an out-of-range find limit '<input>'
    Then CLI graph usage reports <number> outside the limit range

    Examples:
      | input                  | number      |
      | [space]-０_１０[space] | -10         |
      | [100 nines]            | [100 nines] |

  Scenario Outline: Reject unsupported traversal filters and out-of-bounds values
    Given the CLI graph request is <request>
    When CLI sets <option> to each of <values>
    Then CLI rejects every value of <option> before navigation

    Examples:
      | request         | option       | values                  |
      | find brew       | --limit      | 0;101;many              |
      | children brew   | --limit      | 0;101;many              |
      | children brew   | --offset     | -1;many                 |
      | context brew    | --depth      | -1;21;many              |
      | path brew serve | --max-depth  | -1;21;many              |
      | source brew     | --max-lines  | 0;501;many              |
      | source brew     | --start-line | 0;many                  |
      | context brew    | --relations  | ; , , ;CALLS,BOGUS;CALL |
      | path brew serve | --relations  | ; , , ;CALLS,BOGUS;CALL |
      | context brew    | --max-nodes  | 0;301;many              |
      | path brew serve | --max-nodes  | 0;301;many              |
      | context brew    | --max-edges  | 0;1001;many             |
      | path brew serve | --max-edges  | 0;1001;many             |

  Scenario: Reject the last depth even if a previous depth was valid
    When CLI builds graph request context brew --depth 2 --depth=-1
    Then CLI graph rejects the final depth as out of range

  Scenario: The final depth replaces an invalid earlier value
    When CLI builds graph request context brew --depth -1 --depth=2
    Then CLI requests context depth 2

  Scenario Outline: Repeated options cannot mask syntax errors
    When CLI builds graph request <request>
    Then CLI graph syntax error identifies <marker>

    Examples:
      | request                                           | marker      |
      | context brew --depth -1 --direction bad --depth=2 | --direction |
      | find --limit 0 --limit=1                          | <QUERY>     |
