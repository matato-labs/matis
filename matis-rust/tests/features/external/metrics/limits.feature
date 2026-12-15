@metrics @fast
Feature: Validate metrics configuration without rounding numeric limits

  Scenario: Project configuration keeps mutation settings separate
    Given a metrics project without configuration
    When the metrics project sets null file lines, zero instability and a mutation rule
    Then metrics loads zero instability but exposes mutations only through project settings

  Scenario: Large integer limits survive configuration and equality checks
    Given a metrics limit of 400 nines
    When metrics loads that file line limit from disk
    Then metrics keeps every integer limit exact and accepts equality

  Scenario: Cycle counts support limits above the machine integer range
    Given a metrics limit of 400 nines
    When metrics checks one circular import group against that limit
    Then the metrics check contains no findings

  Scenario: Long negative limits have abbreviated diagnostics
    Given a negative metrics file limit with 100 nines
    When metrics loads the invalid project configuration
    Then metrics abbreviates the negative integer in the lower bound error

  Scenario: Internal marker text cannot impersonate a nonfinite number
    Given a metrics instability marker string alongside a NaN parameter limit
    When metrics loads the invalid project configuration
    Then metrics reports both a string and a nonfinite parameter count

  Scenario Outline: Compare file counts without rounding <actual>
    Given metrics counts <actual> file lines
    When metrics checks a file limit of <limit>
    Then metrics returns <count> file limit findings

    Examples:
      | actual                 | limit                | count |
      | 18446744073709551617   | 18446744073709551616 | 1     |
      | 18446744073709551616.0 | 18446744073709551615 | 1     |
      | 1.5                    | 1                    | 1     |
      | -1.5                   | 0                    | 0     |

  Scenario Outline: Invalid numeric settings retain their input type for <source>
    Given the invalid metrics configuration is <source>
    When metrics loads the invalid project configuration
    Then the metrics error includes <error>

    Examples:
      | source                                   | error                                                                      |
      | {"maxFileLines":18446744073709551616.5}   | [type=int_type, input_value=1.8446744073709552e+19, input_type=float]       |
      | {"maxFileLines":1e400}                    | [type=int_type, input_value=inf, input_type=float]                          |
      | {"maxParameters":NaN}                     | [type=int_type, input_value=nan, input_type=float]                          |
      | {"mutations":{"rules":[Infinity]}}        | [type=string_type, input_value=inf, input_type=float]                       |
      | {"maxInstability":"NaN"}                  | [type=float_type, input_value='NaN', input_type=str]                        |

  Scenario Outline: Instability must be finite even for <token>
    Given the invalid metrics configuration is {"maxInstability":<token>}
    When metrics loads the invalid project configuration
    Then metrics identifies <display> as nonfinite instability

    Examples:
      | token     | display |
      | NaN       | nan     |
      | Infinity  | inf     |
      | -Infinity | -inf    |
