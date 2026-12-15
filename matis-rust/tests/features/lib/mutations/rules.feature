@mutations @fast
Feature: Select mutation rules and identify eligible candidates
  Scenario: Stable input for mutation identifiers
    When the mutation identifier input contains unordered keys and Unicode
    Then the mutation identifier uses compact recursively sorted JSON without escaping Unicode

  Scenario: Rule availability depends on language
    When the mutation rule mappings are counted by language
    Then the mutation catalog has 24 rules and the supported language mappings
      | elixir     | 18 |
      | python     | 18 |
      | javascript | 20 |
    And the mutation rule validator requires a list of known rules

  Scenario Outline: Retain explicit selections without implicit rules
    Given mutation settings <settings>
    When the mutation settings are validated
    Then the mutation selection retains <count> rules

    Examples:
      | settings                                           | count |
      | {}                                                 | 0     |
      | {"rules":["logical.or-to-and","logical.or-to-and"]} | 2     |

  Scenario Outline: Reject malformed mutation settings
    Given mutation settings <settings>
    When the mutation settings are validated
    Then the mutation settings are rejected

    Examples:
      | settings              |
      | null                  |
      | []                    |
      | {"rules":null}        |
      | {"rules":{}}          |
      | {"rules":[1]}         |
      | {"rules":["unknown"]} |
      | {"replacement":"+"}   |

  Scenario Outline: Exclude unsupported, invalid or non-executable syntax
    Given mutation sample language <language> with source <source>
    When mutation candidates are extracted from the sample
    Then the mutation sample has no candidates

    Examples:
      | language | source                                          |
      | unknown  | a+b                                             |
      | python   | if x > :                                        |
      | python   | # a+b\\nx = 'a+b'                                |
      | rust     | fn test(p: &i32) { let a = *p; }                |
      | elixir   | quote do: a + b\\ndefmacro foo(a), do: a + b     |

  Scenario: Ignore undecodable source
    Given mutation Python source containing invalid UTF-8
    When mutation candidates are extracted from the sample
    Then the mutation sample has no candidates
