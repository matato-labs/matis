@cli
Feature: Saved graph navigation
  Background:
    Given CLI has an indexed brew function

  Scenario Outline: Decimal limits reach the graph service
    When CLI finds brew with limit <input>
    Then CLI returns brew with limit <number>

    Examples:
      | input             | number |
      | [space]1_0[space] | 10     |
      | 𝟸                 | 2      |

  Scenario: Traverse with a Unicode depth
    When CLI requests brew context with depth ٢
    Then CLI returns context with depth 2

  Scenario: Page through children with signed and padded offsets
    When CLI lists brew.py children at offset ０
    Then CLI lists brew first
    When CLI lists brew.py children at offset [space]+０_１[space]
    Then CLI returns no more children

  Scenario: Normalize nonempty relation lists
    When CLI requests duplicate context relations with control whitespace
    Then CLI returns only CALLS and REFERENCES filters
    When CLI requests context relations containing only control whitespace
    Then CLI asks for comma-separated relations

  Scenario Outline: Start beyond the end of the source
    When CLI requests brew source in JSON and text from line <line>
    Then CLI preserves the exact line in both formats and reports an empty final page

    Examples:
      | line                 |
      | 18446744073709551616 |
      | [500 digits]         |

  Scenario Outline: Offsets must fit SQLite storage
    When CLI lists brew.py children at offset <offset>
    Then CLI reports SQLite integer overflow instead of returning another page

    Examples:
      | offset               |
      | 9223372036854775808  |
      | 18446744073709551616 |
      | [100 nines]          |
