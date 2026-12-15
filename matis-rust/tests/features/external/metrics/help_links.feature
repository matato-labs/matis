@metrics @fast
Feature: Direct users to the relevant check guide without changing configured URLs

  Scenario: Every default finding links to a real section in the guide
    Given metrics violations across files, functions, imports and analysis
    Given the metrics settings are {"maxChangeImpact":0,"maxInstability":0}
    When metrics generates findings with those guide settings
    Then metrics links all twelve findings to their own guide sections

  Scenario: A team guide overrides only the parameter rule
    Given the metrics settings are {"helpLinks":{"maxParameters":"https://example.com/parameters#team"}}
    When metrics validates both configuration formats
    Then both metrics formats retain helpLinks unchanged
    Given a metrics function over the line and parameter limits
    When metrics generates findings with those guide settings
    Then metrics retains the function length guide and displays the parameter override
    Given a metrics report without violations
    When metrics generates findings with those guide settings
    Then metrics guide settings create no findings

  Scenario: Dependency guides follow file exclusions
    Given the metrics settings are {"helpLinks":{"maxFanIn":"https://example.com/fan-in","maxFanOut":"https://example.com/fan-out"}}
    When metrics validates both configuration formats
    Then both metrics formats retain helpLinks unchanged
    Given a metrics file shared.rs over both dependency limits
    When metrics generates findings with those guide settings
    Then metrics shows both configured dependency guides
    When metrics excludes shared.rs from dependency checks
    When metrics generates findings with those guide settings
    Then metrics guide settings create no findings

  Scenario: Percent-encoded backslashes are legal in ordinary links
    Given a metrics parse error in broken.rs
    Given the metrics settings are {"helpLinks":{"analysis":"https://example.com/[guide]?a=1&b=%5C#team"}}
    When metrics generates findings with those guide settings
    Then metrics uses the unmodified analysis URL as an autolink

  Scenario: IPv6 links require safe HTML and unchanged JSON
    Given a metrics parse error in broken.rs
    Given metrics IPv6 guide URLs with credentials, quotes and Markdown punctuation
    When metrics renders each IPv6 analysis finding
    Then metrics escapes HTML attributes and link text without changing JSON URLs

  Scenario Outline: Reject unsafe or unknown guide settings <links>
    Given the metrics settings are {"helpLinks":<links>}
    When metrics validates both configuration formats
    Then both metrics formats reject helpLinks

    Examples:
      | links |
      | null |
      | [] |
      | {"typo":"https://example.com"} |
      | {"maxParameters":null} |
      | {"maxParameters":12} |
      | {"maxParameters":""} |
      | {"maxParameters":"javascript:alert(1)"} |
      | {"maxParameters":"https://"} |
      | {"maxParameters":"https:///guide"} |
      | {"maxParameters":"https://#guide"} |
      | {"maxParameters":"https://?guide"} |
      | {"analysis":"https://example.com/with space"} |
      | {"analysis":"https://example.com/<script>"} |
      | {"analysis":"https://example.com/\\u001b"} |

  Scenario Outline: Reject malformed guide authority in <url>
    Given the metrics settings are {"helpLinks":{"maxParameters":"<url>"}}
    When metrics validates both configuration formats
    Then both metrics formats reject helpLinks.maxParameters

    Examples:
      | url |
      | https://@ |
      | https://: |
      | https://:443/guide |
      | https://user@/guide |
      | http://[not-an-ip]/guide |
      | http://[::1/guide |
      | https://docs.example.com:abc/checks#parameters |
      | https://example.com:65536/guide |
      | https://exa%00mple.com/guide |

  Scenario Outline: Preserve valid HTTP guide <url>
    Given the metrics settings are {"helpLinks":{"maxParameters":"<url>"}}
    When metrics validates both configuration formats
    Then both metrics formats retain helpLinks unchanged

    Examples:
      | url |
      | https://example.com/guide?topic=parameters#team |
      | HTTPS://docs.example.com/guide |
      | hTtP://localhost/guide |
      | http://localhost:8080/guide |
      | http://127.0.0.1/guide |
      | http://[::1]:8080/guide |
      | https://user:password@example.com/guide |
      | https://bücher.example/guide%20name |

  Scenario: Accept local analysis documentation
    Given the metrics analysis guide URL is http://localhost/guide
    When metrics validates both configuration formats
    Then both metrics formats retain helpLinks unchanged

  Scenario: Reject literal backslashes in http://\example.com/guide
    Given the metrics analysis guide URL is http://\example.com/guide
    When metrics validates both configuration formats
    Then both metrics formats explain the forbidden analysis URL backslash

  Scenario: Reject literal backslashes in https://\example.com/guide
    Given the metrics analysis guide URL is https://\example.com/guide
    When metrics validates both configuration formats
    Then both metrics formats explain the forbidden analysis URL backslash

  Scenario: Reject literal backslashes in http://\\example.com/guide
    Given the metrics analysis guide URL is http://\\example.com/guide
    When metrics validates both configuration formats
    Then both metrics formats explain the forbidden analysis URL backslash

  Scenario: Reject literal backslashes in https://\\example.com/guide
    Given the metrics analysis guide URL is https://\\example.com/guide
    When metrics validates both configuration formats
    Then both metrics formats explain the forbidden analysis URL backslash

  Scenario: Reject literal backslashes in http://example.com/a\b
    Given the metrics analysis guide URL is http://example.com/a\b
    When metrics validates both configuration formats
    Then both metrics formats explain the forbidden analysis URL backslash

  Scenario: Reject literal backslashes in https://example.com/a\b
    Given the metrics analysis guide URL is https://example.com/a\b
    When metrics validates both configuration formats
    Then both metrics formats explain the forbidden analysis URL backslash

  Scenario: Reject literal backslashes in http://example.com/?q=\x#\y
    Given the metrics analysis guide URL is http://example.com/?q=\x#\y
    When metrics validates both configuration formats
    Then both metrics formats explain the forbidden analysis URL backslash

  Scenario: Reject literal backslashes in https://example.com/?q=\x#\y
    Given the metrics analysis guide URL is https://example.com/?q=\x#\y
    When metrics validates both configuration formats
    Then both metrics formats explain the forbidden analysis URL backslash
