@pipeline
Feature: Reproducible pipeline comparisons
  Scenario Outline: Sample inputs and reference outputs belong to the checkout
    When the pipeline locates the <name> directory
    Then the pipeline directory is local and not a symbolic link

    Examples:
      | name         |
      | code_samples |
      | snapshots    |

  Scenario: Identical graphs match
    Given a pipeline graph with ordered nodes and inferred confidence
    When the pipeline compares an identical graph
    Then the pipeline graphs match

  Scenario Outline: Graph order and fields are significant
    Given a pipeline graph with ordered nodes and inferred confidence
    When the pipeline compares a graph <change>
    Then the pipeline graphs differ

    Examples:
      | change              |
      | with reversed nodes |
      | without confidence  |

  Scenario: Machine-specific navigation metadata does not affect graph comparisons
    Given a navigation response with ordered nodes, call evidence and source lines
    When navigation normalizes the response for comparison
    Then navigation replaces only checkout paths and revision metadata without changing the original

  Scenario Outline: Navigation cannot hide a revision mismatch
    Given a navigation response with ordered nodes, call evidence and source lines
    And the navigation response disagrees with the stored <field>
    When navigation normalizes the response for comparison
    Then navigation rejects the inconsistent response

    Examples:
      | field         |
      | repositoryId  |
      | graphRevision |
      | indexedAt     |
