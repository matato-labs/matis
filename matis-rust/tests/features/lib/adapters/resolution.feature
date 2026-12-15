@adapters @fast
Feature: Package and scope resolution

  Scenario: the adapter retains both Java matches in repository order but none for Kotlin
    Given the adapter has two Java definitions of p.A in reverse path order
    When the adapter indexes package declarations
    Then the adapter retains both Java matches in repository order but none for Kotlin

  Scenario: Import path cache
    Given the adapter has a script and a sibling library
    When the adapter caches a relative library lookup
    Then the adapter reuses that result but not for another path

  Scenario: Nested binding precedence
    Given the adapter has a script and a sibling library
    When the adapter binds x in nested scopes
    Then the adapter chooses the narrower scope until a tie blocks fallback

  Scenario: the Go adapter finds only two local declarations and keeps only the missing named import
    Given the Go adapter has matching package names across directories and a different package nearby
    When the Go adapter indexes packages
    Then the Go adapter finds only two local declarations and keeps only the missing named import

  Scenario: the Java adapter keeps both Java boxes but no unique import key
    Given the Java adapter has two Java boxes and one Kotlin box in demo
    When the Java adapter indexes packages
    Then the Java adapter keeps both Java boxes but no unique import key

  Scenario: the Go adapter confines the declaration to the loop but assigns in the block
    Given the Go adapter has a range declaration and a range assignment
    When the Go adapter indexes variable scopes
    Then the Go adapter confines the declaration to the loop but assigns in the block

  Scenario: the script adapter preserves both equal spans in order across cache copies
    Given the script adapter has a Python class spanning the entire module
    When the script adapter indexes the class scope
    Then the script adapter preserves both equal spans in order across cache copies

  Scenario: the adapter sorts the inventory and shows no hooks for c
    Given the adapter inventory lists z, go and c
    When the adapter registers only go for receiver resolution
    Then the adapter sorts the inventory and shows no hooks for c

  Scenario: the adapter shares script assignments and gives unknown languages block scope only
    Given the adapter supports JavaScript and TSX
    When the adapter loads assignment policies
    Then the adapter shares script assignments and gives unknown languages block scope only

  Scenario: the adapter resolves only unique paths and groups sibling files by package
    Given the adapter imports a relative module a from main.js
    When the adapter compares direct files and directory packages
    Then the adapter resolves only unique paths and groups sibling files by package

  Scenario Outline: Module identity depends on the source root
    Given the Python adapter has <file> under root <root>
    When the Python adapter determines the module name
    Then the adapter reports `<name>`

    Examples:
      | file | root | name |
      | src/pkg/__init__.py | src | pkg |
      | src/pkg/a.py | project | src.pkg.a |
      | __init__.py | project | none |
