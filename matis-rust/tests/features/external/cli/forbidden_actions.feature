@cli
Feature: Source policies in project checks
  Scenario: Check actual calls across languages, globs and ignore rules
    Given CLI has a clock policy across supported languages
    When CLI checks project policies as json
    Then CLI reports each forbidden call once only in matching nonignored files

  Scenario: Report explicit constructor use with policy advice
    Given CLI has constructor and call policies for Java and TypeScript
    When CLI checks project policies as json
    Then CLI distinguishes explicit constructors from calls, references and shadowed names
    When CLI checks project policies as markdown
    Then CLI Markdown includes the Java location and escaped advice
    When CLI configures an empty constructor policy list
    And CLI checks project policies as json
    Then CLI reports no policy violations

  Scenario: An invalid policy must not overwrite previously saved facts
    Given CLI has an initialized database and a policy forbidding tick
    When CLI checks policies and saves the graph
    Then CLI reports tick and saves its graph despite the violation
    When CLI replaces tick with tock and configures invalid paths, messages and types
    And CLI checks policies and saves the graph
    Then CLI reports all invalid policy fields and preserves the previous graph

  Scenario: Elixir specifications and function references are not calls
    Given CLI has an Elixir timer policy covering calls and type names
    When CLI checks project policies as json
    Then CLI reports only the Elixir capture body and direct call

  Scenario: Resolve Java imports after leaving a local scope
    Given CLI has a Java clock policy with record and resource shadows
    When CLI checks project policies as json
    Then CLI reports only the imported Java clock outside shadow scopes

  Scenario: Disallow direct dependencies without rejecting indirect access
    Given CLI has a UI policy allowing storage access only through a service
    When CLI checks project policies as json
    Then CLI reports no policy violations
    When CLI project adds two direct imports of the storage model
    And CLI checks project policies as json
    Then CLI reports one forbidden dependency at the first import with service advice
    When CLI removes the project policies
    And CLI checks project policies as json
    Then CLI reports no policy violations
