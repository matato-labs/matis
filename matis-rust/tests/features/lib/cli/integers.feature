@cli @fast
Feature: Decimal option compatibility
  Scenario Outline: Normalize signed Unicode digits
    When CLI normalizes decimal '<text>'
    Then CLI returns decimal <value>

    Examples:
      | text               | value |
      | [space]1_0[space]  | 10    |
      | １００             | 100   |
      | ٢                  | 2     |
      | 𝟚𝟜                 | 24    |
      | +०_२               | 2     |
      | -０_０             | 0     |
      | [U+0085]١٠[U+00A0] | 10    |

  Scenario Outline: Reject incomplete numbers and nondecimal notation
    When CLI normalizes decimal '<text>'
    Then CLI rejects the decimal

    Examples:
      | text      |
      |           |
      | [space]   |
      | +         |
      | _1        |
      | 1_        |
      | 1__0      |
      | 1 0       |
      | ²         |
      | 四        |
      | 1.0       |
      | 0x10      |
      | −1        |
      | [U+001C]1 |
      | 1[U+001F] |

  Scenario: Accept the maximum number of decimal digits
    Given the CLI decimal starts with 4300 copies of digit 9
    When CLI normalizes the decimal with suffix ''
    Then CLI accepts the decimal

  Scenario Outline: Count leading zeros toward the digit limit
    Given the CLI decimal starts with <count> copies of digit <digit>
    When CLI normalizes the decimal with suffix '<tail>'
    Then CLI rejects the decimal

    Examples:
      | count | digit | tail |
      | 4301  | 9     |      |
      | 4300  | 0     | 1    |

  Scenario: Compare numbers larger than a machine integer
    When CLI compares a hundred-digit magnitude with option bounds
    Then CLI accepts only the positive value with no upper bound

  Scenario: Diagnostic quoting
    When CLI quotes control characters and a nonbreaking space for diagnostics
    Then CLI escapes whitespace and avoids quoting the apostrophe

  Scenario: Count digits before removing zeros and exclude separators at the limit
    Given the CLI decimal starts with 4299 copies of digit ０
    When CLI normalizes the decimal with suffix '_٢'
    Then CLI returns decimal 2

  Scenario: Reject a separated Unicode digit beyond the limit
    Given the CLI decimal starts with 4300 copies of digit ０
    When CLI normalizes the decimal with suffix '_٢'
    Then CLI rejects the decimal
