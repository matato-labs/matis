@parsing
Feature: Bundled parsers and safe repository discovery

  Scenario: Builds require a complete static parser bundle
    Given the parser build guard is compiled
    When the parser build guard checks these configurations
      | languages  | mode    | decision |
      |            |         | reject   |
      | python     | static  | reject   |
      | catalog    | dynamic | reject   |
      | catalog    | static  | accept   |
      | padded ALL | static  | accept   |
      | *          | static  | accept   |
    Then the parser build guard accepts only complete static bundles and explains rejections

  Scenario: Installed binaries work offline
    Given a relocated Matis binary and one source per supported parser
    When Matis checks the parser samples without a network manifest or installed grammars
    Then every parser sample has only a file length finding and no parser cache is created

  @unix
  Scenario Outline: An unreadable source directory cannot erase an index
    Given source discovery has saved a Python repository graph
    When source discovery reindexes with directory permissions <mode>
    Then source discovery reports an inspection error and preserves the saved revision and facts

    Examples:
      | mode |
      | 000  |
      | 400  |
