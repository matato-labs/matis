@cli @fast
Feature: Passing options to command handlers
  Scenario Outline: Resolve aliases, attached values, defaults and repeated options
    When CLI parses options for '<command>' with '<args>'
    Then CLI passes option <option> as <value>

    Examples:
      | command      | args                         | option      | value        |
      | index        | -f folder                    | --folder    | folder       |
      | index        | --f folder                   | --folder    | folder       |
      | index        | --folder folder              | --folder    | folder       |
      | index        | -ffolder                     | --folder    | folder       |
      | report       | -f/tmp/project --format=json | --folder    | /tmp/project |
      | report       | -f/tmp/project --format=json | --format    | json         |
      | report       | --folder --help              | --folder    | --help       |
      | graph path   | from to --direction both     | --max-depth | 6            |
      | graph path   | from to --direction both     | --direction | both         |
      | graph source | one two --format text        | --format    | text         |

  Scenario Outline: Reject incomplete or unsupported values
    When CLI parses options for '<command>' with '<args>'
    Then CLI rejects these options

    Examples:
      | command      | args               |
      | index        | -f                 |
      | index        | --f                |
      | index        | --folder           |
      | graph source | brew --format JSON |

  Scenario Outline: Keep literal arguments in order
    When CLI parses options for 'graph <command>' with '<args>'
    Then CLI passes positional arguments <values>

    Examples:
      | command | args                     | values  |
      | show    | -- --help                | --help  |
      | find    | -- --help                | --help  |
      | path    | from to --direction both | from to |
      | source  | one two --format text    | one two |

  Scenario Outline: Only a standalone help flag requests help
    When CLI parses options for '<command>' with '<args>'
    Then CLI option parsing stops with <reason>

    Examples:
      | command    | args            | reason       |
      | report     | --format --help | InvalidValue |
      | graph find | --help          | DisplayHelp  |

  Scenario: Saving requires an explicit flag
    When CLI parses options for 'report' with ''
    Then CLI report saving is disabled
    When CLI parses options for 'report' with '--save --folder one --folder two'
    Then CLI report saving is enabled
    And CLI passes option --folder as two

  Scenario Outline: Accept decimal limits
    When CLI reads the find limit '<input>'
    Then CLI reads a limit of <number>

    Examples:
      | input             | number |
      | [space]1_0[space] | 10     |
      | [tab]+10[newline] | 10     |
      | １００            | 100    |
      | ٢                 | 2      |
      | 𝟡                 | 9      |
      | १_०               | 10     |

  Scenario Outline: Distinguish invalid integers from out-of-range numbers
    When CLI reads the find limit '<input>'
    Then CLI reports a limit error: <reason>

    Examples:
      | input                  | reason                                     |
      | many                   | 'many' is not a valid integer range.       |
      | [space]-０_１０[space] | -10 is not in the range 1<=x<=100.         |
      | +00[100 nines]         | [100 nines] is not in the range 1<=x<=100. |

  Scenario: Unbounded source positions
    When CLI reads a 500-digit source start line
    Then CLI retains every source line digit

  Scenario: Compact output remains readable JSON
    When CLI serializes compact JSON with quoted punctuation and Unicode
    Then CLI preserves strings and spaces array separators
