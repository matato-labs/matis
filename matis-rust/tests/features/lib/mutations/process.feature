@mutations @serial @unix
Feature: Clean up interrupted mutation commands
  Background:
    Given a mutation subprocess project

  Scenario Outline: Stop descendants after the parent command <behavior>
    When the mutation command starts a child and <behavior>
    Then the mutation process group stops with outcome <outcome>

    Examples:
      | behavior  | outcome  |
      | exits     | survived |
      | times out | timeout  |

  Scenario Outline: Restore a mutation after <signal>
    When the active mutation runner receives <signal>
    Then the mutation runner restores its handlers and source without recording a result

    Examples:
      | signal  |
      | SIGINT  |
      | SIGTERM |
