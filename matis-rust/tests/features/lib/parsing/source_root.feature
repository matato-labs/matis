@parsing
Feature: Source reads stay inside the repository

  Background:
    Given the source reader pins a repository and its source directory

  Scenario: Directory and file changes cannot redirect an open reader
    When the source directory becomes an external alias
    Then the source reader rejects the alias but the pinned directory still supplies internal bytes
    When the pinned source file becomes an external alias
    Then neither source descriptor follows the file alias

  Scenario: Report a cyclic alias
    When a source alias points to itself
    Then the source reader reports an alias loop

  Scenario: Keep reading the original repository after a replacement
    When another repository replaces the pinned source root
    Then the source reader still reads the original file
