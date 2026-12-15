@parsing
Feature: Source file discovery

  Background:
    Given an empty source discovery root

  Scenario: Only files with a dedicated grammar enter analysis
    Given source discovery has files file.py file.js file.jsx file.ts file.tsx file.java file.kt file.go file.rs file.ex
    And source discovery has files file.c file.cpp file.cs file.php file.rb file.lua file.json file.csv .gitignore Makefile
    When source discovery scans the root
    Then source discovery recognizes only these dedicated grammars
      | path      | grammar    |
      | file.py   | python     |
      | file.js   | javascript |
      | file.jsx  | javascript |
      | file.ts   | typescript |
      | file.tsx  | tsx        |
      | file.java | java       |
      | file.kt   | kotlin     |
      | file.go   | go         |
      | file.rs   | rust       |
      | file.ex   | elixir     |
    And source discovery cannot classify file.c file.cpp file.cs file.php file.rb file.lua file.json file.csv .gitignore Makefile
    And source discovery rejects grammars c cpp csharp php phpdoc ruby rbs lua json csv ziggy_schema

  Scenario: Normalize parent segments before checking existence
    When source discovery validates missing/..
    Then source discovery resolves the original root
    When source discovery validates missing
    Then source discovery rejects the missing root

  Scenario: Keep internal alias spelling without escaping the root
    Given source discovery has files main.py
    And source discovery has internal, escaping, cyclic and dangling aliases
    When source discovery scans the root
    Then source discovery finds Python paths alias.py main.py

  Scenario: Double hyphens do not subtract a character
    Given source discovery has files x.py
    And source discovery rules in .gitignore are [a-z--x].py
    When source discovery scans the root
    Then source discovery finds Python paths none

  Scenario: Nested Git exceptions replace defaults but cannot override Matis exclusions
    Given source discovery has files node_modules/a.py main.py
    When source discovery scans the root
    Then source discovery finds Python paths main.py
    Given source discovery rules in .gitignore are *.py !main.py
    And source discovery rules in node_modules/.gitignore are !a.py
    When source discovery scans the root
    Then source discovery finds Python paths main.py node_modules/a.py
    Given source discovery rules in .matisignore are node_modules/
    When source discovery scans the root
    Then source discovery finds Python paths main.py
