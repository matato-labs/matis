@metrics @fast
Feature: Compute dependency impact and skip files without callables

  Scenario: Unknown syntax needs no parser when the file has no functions
    Given a metrics file in an unsupported language without symbols
    When metrics measures the file callables
    When a measured class is added to the metrics file
    When metrics measures the file callables
    Then metrics leaves the class and source unchanged

  Scenario: Self-edges and cycles on three nodes
    Given all 512 three-node metrics graphs
    When metrics calculates peer counts, instability and impact
    Then metrics matches distinct peer counts and a reverse walk from every node

  Scenario: Duplicate edges, diamonds, isolates and large connected components
    Given metrics graphs with diamond merges and cycles of up to 70 nodes
    When metrics calculates peer counts, instability and impact
    Then metrics matches distinct peer counts and a reverse walk from every node

  Scenario: Unknown endpoints cannot change internal scores
    Given a metrics edge from a to b, a self-edge, missing peers and an isolate
    When metrics computes dependency scores
    Then metrics counts only a and b as peers and keeps the isolated node

  Scenario: Long dependency chains do not exhaust the stack
    Given a metrics dependency chain of 4096 nodes
    When metrics computes dependency scores
    Then metrics reports impact zero at the start and 4095 at the end

  Scenario Outline: Default and explicit line limits for <settings>
    Given the metrics settings are <settings>
    When metrics validates line limits
    Then metrics allows <file> file lines and <function> function lines

    Examples:
      | settings                                   | file | function |
      | {}                                         | 700  | 150      |
      | {"maxFileLines":500,"maxFunctionLines":80} | 500  | 80       |

  Scenario Outline: File limits must be nonnegative integers, not <limit>
    Given the metrics settings are {"maxFileLines":<limit>}
    When metrics validates line limits
    Then metrics rejects the file limit without coercion

    Examples:
      | limit |
      | -1    |
      | true  |
      | "2"   |
      | 2.5   |

  Scenario Outline: Unknown project options fail validation for <settings>
    Given the metrics settings are <settings>
    When metrics validates project settings
    Then metrics rejects the unknown project option

    Examples:
      | settings                            |
      | {"unexpected":1}                    |
      | {"mutations":{"rules":["unknown"]}} |
