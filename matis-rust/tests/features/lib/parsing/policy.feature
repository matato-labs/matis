@parsing @fast
Feature: Directory and file exclusion precedence

  Scenario: Nested exceptions cannot leak into siblings
    Given source rules exclude Python in Git and blocked.py in Matis
    When the source rules for src allow keep.py and blocked.py in Git
    Then source rules share parent exclusions but only src includes keep.py and blocked.py stays excluded

  Scenario: Only matching local rules override their parent
    Given source rules ignore Python files and cache directories
    When source rules except keep.py and exclude unrelated.txt under src
    Then source rules retain unmatched parent rules and distinguish files from directories
      | path      | type      | result   |
      | keep.py   | file      | included |
      | drop.py   | file      | ignored  |
      | other.txt | file      | included |
      | cache     | directory | ignored  |
      | cache     | file      | included |

  Scenario Outline: Git replaces defaults but cannot override Matis or metadata exclusions
    Given source directory rules use <mode> exclusions alongside Matis
    When source discovery evaluates directory exceptions
    Then source directory rules allow only <paths>

    Examples:
      | mode    | paths                              |
      | default | git-only src                       |
      | Git     | node_modules my-generated-code src |

  Scenario: Neither file policy can override a veto
    Given source rules contain conflicting Git and Matis file exceptions
    Then source rules require both policies to include a file
      | path     | result  |
      | .git     | exclude |
      | keep.py  | include |
      | drop.py  | exclude |
      | matis.py | exclude |
      | note.txt | include |

  @manual
  Scenario: Measure the cost of inheriting rules
    Given source rules inherit 320 patterns
    When source rules are cloned 500 times
    Then source rule cloning time is reported
