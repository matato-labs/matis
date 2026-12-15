@metrics @fast
Feature: Build metrics from repository structure and callable scopes

  Scenario: Empty repositories retain the root module and zero counts
    Given an empty metrics repository
    When metrics builds the repository artifact
    Then the metrics artifact has only the repository and an isolated root module

  Scenario: Module order does not depend on file order
    Given metrics files in z/q, a and the root with two lines each
    When metrics builds the repository artifact
    Then metrics sorts modules by path and preserves file size and ancestry

  Scenario: Type-only imports contribute to instability and edits require revalidation
    Given a metrics repository with a type-only import from a.py to b.py
    When metrics builds the repository artifact
    Then metrics records a file edge and full instability for a.py
    Then metrics rejects a boolean fan-in and an unexpected node field after editing

  Scenario: Project calls and imports onto the nearest common level
    Given metrics calls within a class and across files in one module
    When metrics projects dependencies by level
    Then metrics keeps file order, combines edge evidence and omits module self-edges

  Scenario: A callable import closes a file cycle only with a runtime return import
    Given a metrics callable importing its own file and a file that imports back
    When metrics identifies circular imports
    Then metrics reports only the two cross-file imports in the cycle
    When the metrics return import becomes type-only
    When metrics identifies circular imports
    Then metrics reports no import groups

  Scenario: Unicode file names produce stable cycle identifiers
    Given a metrics file named é🦀 importing itself
    When metrics identifies circular imports
    Then the metrics cycle identifier hashes ASCII-escaped JSON

  Scenario: Exclude nested functions from the outer complexity score
    Given a metrics Python function with two parameters, nested loops and a nested function
    When metrics measures the file callables
    Then metrics counts eight lines, two parameters, complexity six and depth three

  Scenario: Alternative conditions do not increase nesting
    Given a metrics Python function with if and two elif branches
    When metrics scores the Python decisions
    Then metrics counts four paths at depth one

  Scenario: Without a language policy exception nesting stays unavailable
    Given a metrics JavaScript function with nested try statements
    When metrics scores complexity without a language policy
    Then metrics omits exception nesting even after a JSON round trip

  Scenario: Empty files retain zero values in the report
    Given a metrics artifact with an empty a.py and no dependencies
    When metrics builds the artifact report
    Then metrics renders zeros and unavailable instability in the complete Markdown report

  Scenario: Legacy imports do not hide invalid edges
    Given a legacy metrics artifact with empty imports
    When metrics builds the artifact report
    Then metrics treats absent edges like empty edges but rejects null, object and string edges

  Scenario: Missing parameter counts fail a check but isolated files need no instability
    Given a metrics report with unavailable parameters and an isolated file
    When metrics checks zero parameter and instability limits
    Then metrics renders only the missing parameter finding and a success message for no findings
