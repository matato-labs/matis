@mutations @fast
Feature: Match mutation targets and combine their results
  Scenario Outline: Match project-relative paths against rooted globs
    Given mutation source glob <pattern>
    When the mutation target checks <path>
    Then the mutation target match is <matches>

    Examples:
      | pattern          | path                     | matches |
      | src/module/**    | src/module/a/file.py     | true |
      | src/module/**    | src/module_other/file.py | false |
      | src/*.py         | src/a/file.py            | false |
      | src/*.py         | src/file.py              | true |
      | src/**/file.py   | src/file.py              | true |
      | src/**/file.py   | src/a/b/file.py          | true |
      | src/**/right.py  | src/a/wrong.py           | false |
      | src/test_?.py    | src/test_a.py            | true |
      | src/[ab].py      | src/c.py                 | false |
      | [!a-c]           | d                        | true |
      | [!a-c]           | b                        | false |
      | []]              | ]                        | true |
      | [                | [                        | true |
      | *                | .hidden                  | true |

  Scenario Outline: Combine target outcomes independently of execution order
    When mutation targets report <first> and <second>
    Then the mutation outcome is <expected> in either order

    Examples:
      | first            | second                   | expected |
      | survived         | survived                 | survived |
      | survived         | error                    | error |
      | survived         | timeout                  | timeout |
      | timeout          | error                    | error |
      | killed           | error                    | killed |
      | timeout          | killed                   | killed |

  Scenario Outline: Reject invalid target fields
    Given mutation target unit overrides <field> with <value>
    When the mutation settings are validated
    Then the mutation settings are rejected

    Examples:
      | field          | value            |
      | sources        | []               |
      | sources        | [""]             |
      | sources        | ["../escape/**"] |
      | sources        | ["/absolute/**"] |
      | sources        | ["a\\\\b"]       |
      | command        | []               |
      | command        | [" "]            |
      | timeoutSeconds | 0                |
      | timeoutSeconds | true             |
      | timeoutSeconds | 1.0              |
      | cwd            | null             |
      | extra          | 1                |

  Scenario Outline: Reject ambiguous target names
    Given a mutation target named "<name>"
    When the mutation settings are validated
    Then the mutation settings are rejected

    Examples:
      | name   |
      |        |
      | all    |
      | a,b    |

  Scenario: Reject leading whitespace
    Given a mutation target named " unit"
    When the mutation settings are validated
    Then the mutation settings are rejected

  Scenario: Reject trailing whitespace
    Given a mutation target named "unit "
    When the mutation settings are validated
    Then the mutation settings are rejected

  Scenario: Preserve declaration order and supply a default timeout
    Given mutation targets z and a in that order
    When the mutation settings are validated
    Then mutation targets stay in declaration order with a 120 second default

  Scenario: Accept arbitrarily large positive integer timeouts
    Given mutation target unit overrides timeoutSeconds with 999999999999999999999999999999
    When the mutation settings are validated
    Then the mutation settings are accepted

  Scenario: Normalize a project target
    Given a mutation target named "unit"
    When the mutation project configuration is validated
    Then mutation project defaults are the project root and 120 seconds

  Scenario Outline: Diagnose invalid nested project fields
    Given mutation target unit overrides <field> with <value>
    When the mutation project configuration is validated
    Then the mutation project error identifies <field> as <reason>

    Examples:
      | field          | value   | reason          |
      | sources        | []      | too_short       |
      | command        | [false] | string_type     |
      | timeoutSeconds | true    | int_type        |
      | timeoutSeconds | 0       | greater_than    |
      | extra          | 1       | extra_forbidden |
