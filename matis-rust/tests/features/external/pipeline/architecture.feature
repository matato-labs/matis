@pipeline
Feature: Storage ownership and application dependencies
  Scenario: Only the composition layer constructs storage
    Given the architecture review includes all Matis Rust modules
    Then the architecture permits only bootstrap to compose storage and factories to reexport it
    And the architecture ensures each table has one repository and repositories do not bypass their boundaries
    And the architecture ensures only the owning service uses each table port and storage types stay in persistence

  Scenario: Services can be composed without circular dependencies
    Given the architecture review includes all Matis Rust modules
    When the architecture review maps dependencies between service declarations
    Then the architecture has no cyclic service dependencies

  Scenario Outline: Mutation discovery stays independent of graph analysis
    Given the architecture review examines <module>
    When the architecture review checks for references to <forbidden>
    Then the architecture review finds no forbidden dependencies

    Examples:
      | module                         | forbidden                                                                                         |
      | mutations/candidates.rs        | indexer metrics parser artifact report services persistence bootstrap                             |
      | parsing/mutation_candidates.rs | mutations                                                                                         |
      | cli/mutations.rs               | indexer analyze_folder analyze_repository build_artifact_report build_report saved_folder_report |
      | cli/mutation_run.rs            | indexer analyze_folder analyze_repository build_artifact_report build_report saved_folder_report |

  Scenario Outline: Imports, aliases, types and calls reveal dependencies
    Given the architecture review examines this Rust source
      """
      <source>
      """
    When the architecture review checks for references to persistence bootstrap metrics parser indexer analyze_folder saved_folder_report
    Then the architecture review detects only <dependency>

    Examples:
      | dependency          | source                                                                        |
      | persistence         | use crate::{persistence::{repositories::repository_store as store}, services}; |
      | bootstrap           | pub use crate::bootstrap as composition;                                      |
      | persistence         | fn f() { crate :: persistence :: repositories :: repository_store(None); }     |
      | persistence         | type Store = crate::persistence::repositories::RepositoryStore;                |
      | metrics             | use crate::metrics as analysis;                                               |
      | parser              | use crate::parsing::{parser as extraction};                                   |
      | indexer             | fn f() { crate::indexer::analyze_repository(root); }                          |
      | analyze_folder      | use crate::services::repositories::analyze_folder as collect;                 |
      | saved_folder_report | fn f() { service.saved_folder_report(root); }                                 |

  Scenario: Comments, declarations and strings do not cross boundaries
    Given the architecture review examines this Rust source
      """
      // use crate::persistence::repositories;
      pub mod persistence;
      use crate::services::{/* persistence */ repositories};
      fn f() { let _ = "crate::bootstrap::repository_service(None)"; }
      """
    When the architecture review checks for references to persistence bootstrap
    Then the architecture review finds no forbidden dependencies

  Scenario Outline: Repositories cannot call application services or bootstrap
    Given the architecture review examines this Rust source
      """
      <source>
      """
    When the architecture review applies the node repository ownership rules
    Then the architecture rejects the application dependency

    Examples:
      | source                                                       |
      | use crate::{services::{nodes::NodeService}, domain};          |
      | pub use crate::services::nodes as capability;                 |
      | fn bypass() { crate::bootstrap::repository_service(None); }   |

  Scenario Outline: Grouping, aliasing and wildcards do not hide sibling repositories
    Given the architecture review examines this Rust source
      """
      <source>
      """
    When the architecture review resolves imports of the files repository
    Then the architecture review finds a repository reference

    Examples:
      | source                                                              |
      | use crate::{persistence::{files as sibling}, domain};                |
      | use crate::{domain::repositories, persistence::{files as sibling}};  |
      | use crate::{services::nodes, persistence::{files as sibling}};       |
      | use super::{files as sibling, database};                             |
      | use crate::persistence as sibling;                                   |
      | use super::*;                                                        |
      | type Store = crate::persistence::files::Store;                        |

  Scenario Outline: Similar names outside persistence do not imply repository access
    Given the architecture review examines this Rust source
      """
      <source>
      """
    When the architecture review resolves imports of the repositories repository
    Then the architecture review finds no repository reference

    Examples:
      | source                                                                     |
      | use crate::domain::{repositories, storage::FilePort};                       |
      | use crate::services::{repositories::RepositoryService, nodes::NodeService}; |
      | use super::{database::run, models::graph_nodes};                            |
