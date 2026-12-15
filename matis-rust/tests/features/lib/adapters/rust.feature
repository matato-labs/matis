@adapters @fast
Feature: Rust module identities and member lookup

  Scenario: super resolves only inside the child and exposes just the parent declarations
    Given the Rust adapter has nested inline modules
    When the Rust adapter indexes the modules
    Then the Rust adapter finds that super resolves only inside the child and exposes just the parent declarations

  Scenario: the custom files resolve without following the cycle
    Given the Rust adapter has path overrides for external and inline modules with a cycle
    When the Rust adapter indexes the modules
    Then the Rust adapter finds that the custom files resolve without following the cycle

  Scenario: only the fully qualified child has a unique key
    Given the Rust adapter has two mounts for one module
    When the Rust adapter indexes the modules
    Then the Rust adapter finds that only the fully qualified child has a unique key

  Scenario: the unreferenced owner becomes the root and exposes its leaf
    Given the Rust adapter has a module tree without standard entry files
    When the Rust adapter indexes the modules
    Then the Rust adapter finds that the unreferenced owner becomes the root and exposes its leaf

  Scenario: equal spans retain insertion order and duplicate identities are ambiguous
    Given the Rust adapter has an inline module with three coincident scope registrations
    When the Rust adapter indexes the modules
    Then the Rust adapter finds that equal spans retain insertion order and duplicate identities are ambiguous

  Scenario: Competing entry roots
    Given the Rust adapter has competing library and binary roots
    When the Rust adapter indexes the modules
    Then the Rust adapter cannot choose a crate key

  Scenario: Empty repository
    Given the Rust adapter has no files
    When the Rust adapter indexes the modules
    Then the Rust adapter has no crate files

  Scenario: an inherent implementation of an imported type
    Given the Rust adapter has an inherent implementation of an imported type
    When the Rust adapter resolves calls
    Then the Rust adapter finds exactly one instance method named run

  Scenario: 500 inline modules in one file
    Given the Rust adapter has 500 inline modules in one file
    When the Rust adapter resolves calls
    Then the Rust adapter finds 501 shared scopes and borrows the nearest scope without cloning

  Scenario: Receiver boundaries
    Given the metric adapter receives rust source
      """
      fn f() {}
      """
    When the metric adapter parses the source
    Then the Rust adapter rejects qualified Unicode receivers but not combining marks
