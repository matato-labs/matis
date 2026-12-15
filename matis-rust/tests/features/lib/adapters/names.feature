@adapters @fast
Feature: Directive names, type boundaries and Unicode escapes

  Scenario Outline: Java import path
    Given the adapter examines `<input>`
    When the adapter determines the Java import path
    Then the adapter reports `<result>`

    Examples:
      | input | result |
      | import static a.B.run; | a.B.run |
      | import a.B; // 'preferred' | preferred |
      | [space]not an import[space] | not an import |

  Scenario Outline: Java import name
    Given the adapter examines `<input>`
    When the adapter determines the Java import name
    Then the adapter reports `<result>`

    Examples:
      | input | result |
      | [U+0301]import café.Type; | café.Type |
      | [U+200C]import pkg.Type; | pkg.Type |
      | éimport pkg.Type; | fallback |
      | ²import pkg.Type; | fallback |
      | _import pkg.Type; | fallback |
      | import cafe[U+0301].Type; | cafe |
      | import a[U+200C].Type; | a |
      | import a².Type; | a².Type |
      | ximport import Good; | Good |

  Scenario Outline: Java package
    Given the adapter examines `<input>`
    When the adapter determines the Java package
    Then the adapter reports `<result>`

    Examples:
      | input | result |
      | [U+0301]package café.Type; | café.Type |
      | épackage ignored; | none |

  Scenario Outline: Go import alias
    Given the adapter examines `<input>`
    When the adapter determines the Go import alias
    Then the adapter reports `<result>`

    Examples:
      | input | result |
      | aé "pkg" | aé |
      | a² "pkg" | a² |
      | $_ "pkg" | $_ |
      | a[U+0301] "pkg" | none |
      | a[U+200C] "pkg" | none |
      | é "pkg" | none |

  Scenario Outline: Kotlin import alias
    Given the adapter examines `<input>`
    When the adapter determines the Kotlin import alias
    Then the adapter reports `<result>`

    Examples:
      | input | result |
      | [U+0301]as Café | Café |
      | [U+200C]as Local | Local |
      | as A² | A² |
      | as Cafe[U+0301] | Cafe |
      | éas Local | none |
      | ²as Local | none |
      | _as Local | none |

  Scenario Outline: Kotlin import path
    Given the adapter examines `<input>`
    When the adapter determines the Kotlin import path
    Then the adapter reports `<result>`

    Examples:
      | input | result |
      | [U+0301]import café.Type as Local | café.Type |
      | import cafe[U+0301].Type | cafe |
      | éimport pkg.Type | éimport pkg.Type |

  Scenario Outline: Python import path
    Given the adapter examines `<input>`
    When the adapter determines the Python import path
    Then the adapter reports `<result>`

    Examples:
      | input | result |
      | import é² | é² |
      | import e[U+0301] | e |
      | x[U+0301]import value | value |
      | import[U+001C]value | value |

  Scenario: Rust import path
    Given the adapter examines `[U+0301]use αⅧ::x[U+0301]tail`
    When the adapter determines the Rust import path
    Then the adapter reports `αⅧ::x`

  Scenario: Elixir alias path
    Given the adapter examines `[U+0301]alias αⅧ.X[U+0301]tail`
    When the adapter determines the Elixir alias path
    Then the adapter reports `αⅧ.X`

  Scenario: script import path
    Given the adapter examines `import A from './a'`
    When the adapter determines the script import path
    Then the adapter reports `./a`

  Scenario Outline: script import clause
    Given the adapter examines `<input>`
    When the adapter determines the script import clause
    Then the adapter reports `<result>`

    Examples:
      | input | result |
      | import type {A as B} from './a' | type {A as B} |
      | import './a' | none |
      | x[U+0301]import value from './a' | value |

  Scenario Outline: named script import status
    Given the adapter examines `<input>`
    When the adapter determines the named script import status
    Then the adapter reports `<result>`

    Examples:
      | input | result |
      | é² as value | true |
      | e[U+0301] as value | false |
      | [U+001C]value[U+001F] | true |

  Scenario: type export status
    Given the adapter examines `export type[U+0301]`
    When the adapter determines the type export status
    Then the adapter reports `true`

  Scenario Outline: generic import path
    Given the adapter examines `<input>`
    When the adapter determines the generic import path
    Then the adapter reports `<result>`

    Examples:
      | input | result |
      | import a[U+0301].b | a |
      | x[U+0301]import foo | foo |
      | import a².b | a².b |
      | import[U+001F]a | a |
      | #include <sys/a.h> | sys/a.h |

  Scenario: last quoted path
    Given the adapter examines `import x from 'a'; 'b'`
    When the adapter determines the last quoted path
    Then the adapter reports `b`

  Scenario Outline: namespace for module a
    Given the adapter examines `<input>`
    When the adapter determines the namespace for module a
    Then the adapter reports `<result>`

    Examples:
      | input | result |
      | import * as x from 'a' | x |
      | from a import b | none |
      | _ "a" | _ |
      | . "a" | none |
      | as x[U+0301] | x |

  Scenario Outline: write status for self.run
    Given the adapter examines `<input>`
    When the adapter determines the write status for self.run
    Then the adapter reports `<result>`

    Examples:
      | input | result |
      | self . run | true |
      | self[U+001C].run | true |
      | self[key] | true |
      | self | true |
      | self.other | false |

  Scenario Outline: standalone String type status
    Given the adapter examines `<input>`
    When the adapter determines the standalone String type status
    Then the adapter reports `<result>`

    Examples:
      | input | result |
      | x[U+0301]String[U+0301]x | true |
      | ⅧString | false |
      | String_ | false |

  Scenario: standalone A.A type status
    Given the adapter examines `xA.A.A`
    When the adapter determines the standalone A.A type status
    Then the adapter reports `true`

  Scenario Outline: Rust Unicode escape code point
    Given the adapter examines `<input>`
    When the adapter determines the Rust Unicode escape code point
    Then the adapter reports `<result>`

    Examples:
      | input | result |
      | latin small letter a | U+0061 |
      | backspace | U+0008 |
      | BYTE ORDER MARK | U+FEFF |
      | VS256 | U+E01EF |
      | Black_Star | none |
      | latinsmalllettera | none |
      | NEW_LINE | none |
      | VS0256 | none |
      | CJK UNIFIED IDEOGRAPH-04E00 | U+4E00 |
      | cjk unified ideograph-4e00 | none |
      | HANGUL SYLLABLE GA | U+AC00 |
      | hangul syllable ga | none |
      | KAWI SIGN REPHA | U+11F02 |
