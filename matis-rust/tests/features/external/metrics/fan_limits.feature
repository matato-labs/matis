@metrics @fast
Feature: Apply dependency limits only to included files

  Scenario: Modules still obey impact and instability checks
    Given a metrics module with 31 incoming and 21 outgoing dependencies
    When metrics checks dependencies with {}
    Then metrics dependency findings are none
    When metrics checks dependencies with {"fanExclude":["**"],"maxChangeImpact":1,"maxInstability":0}
    Then metrics dependency findings are maxChangeImpact,maxInstability

  Scenario: Excluded callers still contribute to peer counts
    Given a metrics dependency from src/a.py to src/b.py
    When metrics checks dependencies with {"maxFileLines":null,"maxFanIn":0,"maxFanOut":0,"fanExclude":["src/a.py"]}
    Then metrics reports only one incoming dependency for src/b.py

  Scenario: Default dependency limits apply to both configuration formats
    Given the metrics settings are {}
    When metrics validates both configuration formats
    Then both metrics formats allow 30 incoming and 20 outgoing dependencies with no exclusions

  Scenario Outline: File limits include their endpoints for <incoming> in and <outgoing> out
    Given a metrics file with <incoming> incoming and <outgoing> outgoing dependencies
    When metrics checks dependencies with {"maxFileLines":null}
    Then metrics dependency findings are <rules>
    When metrics checks dependencies with {"maxFileLines":null,"maxFanIn":null,"maxFanOut":null}
    Then metrics dependency findings are none

    Examples:
      | incoming | outgoing | rules              |
      | 30       | 20       | none               |
      | 31       | 20       | maxFanIn           |
      | 30       | 21       | maxFanOut          |
      | 31       | 21       | maxFanIn,maxFanOut |

  Scenario: Zero limits are active
    Given a metrics file with 1 incoming and 1 outgoing dependencies
    When metrics checks dependencies with {"maxFileLines":null,"maxFanIn":0,"maxFanOut":0}
    Then metrics dependency findings are maxFanIn,maxFanOut

  Scenario Outline: Root-relative exclusions affect only fan rules for <path> with <patterns>
    Given metrics file <path> exceeds all dependency limits and has a parse error
    When metrics checks dependencies with {"fanExclude":<patterns>,"maxChangeImpact":1,"maxInstability":0}
    Then metrics dependency findings are maxFileLines,maxChangeImpact,maxInstability,<remaining>

    Examples:
      | patterns                       | path            | remaining                   |
      | ["/src/a.py"]                  | src/a.py        | analysis                    |
      | ["/src/a.py"]                  | nested/src/a.py | maxFanIn,maxFanOut,analysis |
      | ["src/**/*.py"]                | src/nested/a.py | analysis                    |
      | ["src/"]                       | src/nested/a.py | analysis                    |
      | ["*.py","!src/a.py"]           | src/a.py        | maxFanIn,maxFanOut,analysis |
      | ["*.py","!src/a.py","src/a.py"]| src/a.py        | analysis                    |

  Scenario Outline: Keep valid <rule> values including <value>
    Given the metrics settings are {"<rule>":<value>}
    When metrics validates both configuration formats
    Then both metrics formats retain <rule> unchanged

    Examples:
      | rule      | value |
      | maxFanIn  | null  |
      | maxFanIn  | 0     |
      | maxFanIn  | 30    |
      | maxFanOut | null  |
      | maxFanOut | 0     |
      | maxFanOut | 30    |

  Scenario Outline: Reject invalid <rule> settings such as <value>
    Given the metrics settings are {"<rule>":<value>}
    When metrics validates both configuration formats
    Then both metrics formats reject <rule>

    Examples:
      | rule       | value       |
      | maxFanIn   | -1          |
      | maxFanIn   | 1.0         |
      | maxFanIn   | true        |
      | maxFanIn   | "30"        |
      | maxFanIn   | []          |
      | maxFanOut  | -1          |
      | maxFanOut  | 1.0         |
      | maxFanOut  | true        |
      | maxFanOut  | "30"        |
      | maxFanOut  | []          |
      | fanExclude | null        |
      | fanExclude | "*.py"      |
      | fanExclude | {}          |
      | fanExclude | [1]         |
      | fanExclude | [true]      |
      | fanExclude | ["!"]       |
      | fanExclude | ["[z-a]"]   |

  Scenario: Reject an incomplete escape in a gitignore pattern
    Given the metrics settings are {"fanExclude":["bad\\"]}
    When metrics validates both configuration formats
    Then both metrics formats reject fanExclude
