@parsing @fast
Feature: Source record identity and diagnostics

  Scenario: Anonymous methods keep their parent identity
    Given the parser has native metadata for Brew with an unnamed method
    When the parser assembles symbols for main.py
    Then the parser preserves symbol identity, metadata, one-based coordinates and inheritance evidence

  Scenario: Truncation does not split UTF-8 characters
    Given the parser receives a service call with 301 accented characters
    When the parser extracts call evidence
    Then the parser limits evidence to 300 characters but keeps the full byte span and receiver

  Scenario: Optimized diagnostics match the first issue in source order
    Given the parser has nested errors and missing tokens across grammars
    When the parser locates the first syntax issue in each file
    Then each parser diagnostic matches a complete tree walk including missing tokens

  Scenario: Count bytes rather than characters
    Given the parser receives python source
      """
      é = ;
      other = ;
      """
    When the parser checks syntax
    Then the parser reports the first error at line 1 byte column 6

  Scenario: Valid code has no syntax error
    Given the parser receives python source
      """
      run()
      """
    When the parser checks syntax
    Then the parser reports no syntax issues

  @manual
  Scenario: Measure late diagnostic lookup
    Given the parser receives 10000 valid statements before an error
    When the parser checks syntax
    Then the parser reports the first error at line 10001 byte column 9
    And the parser times 100 repeated diagnostics
