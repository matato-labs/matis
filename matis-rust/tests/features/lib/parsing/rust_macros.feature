@parsing @fast
Feature: Rust macro call visibility

  Scenario Outline: Repeated invocations share one shadow scan
    Given the Rust macro parser repeats 1000 <kind> print invocations
    When the Rust macro parser counts payload calls and shadow checks
    Then the Rust macro parser scans once for <calls> payload calls

    Examples:
      | kind     | calls |
      | standard | 1000  |
      | shadowed | 0     |

  Scenario: A sibling never inherits the preceding payload cache
    Given the Rust macro parser receives fn main() { println!(format!(one())); println!(format!(two())); }
    When the Rust macro parser visits sibling payloads separately
    Then the Rust macro parser exposes one two

  Scenario Outline: Possible unqualified overrides hide both payloads
    Given the Rust macro parser receives <declaration> fn main() { println!(hidden()); println!(also_hidden()); visible(); }
    When the Rust macro parser visits the full file
    Then the Rust macro parser exposes visible

    Examples:
      | declaration                                         |
      | macro_rules! println { ($($x:tt)*) => {} }          |
      | use custom::println;                                |
      | use custom::*;                                      |
      | mod unrelated { macro_rules! println { () => {} } } |

  Scenario Outline: Shadowing std does not hide core macros
    Given the Rust macro parser receives <declaration> fn main() { std::println!(hidden()); core::println!(visible()); }
    When the Rust macro parser visits the full file
    Then the Rust macro parser exposes visible

    Examples:
      | declaration                 |
      | mod std {}                  |
      | use custom as std;          |
      | extern crate custom as std; |

  Scenario Outline: Qualified and nested invocations respect the origin and enclosing payloads
    Given the Rust macro parser receives <source>
    When the Rust macro parser visits the full file
    Then the Rust macro parser exposes <calls>

    Examples:
      | source                                                                                                                                                                                           | calls                    |
      | use std::println; fn main() { println!(visible()); }                                                                                                                                             | visible                  |
      | macro_rules! println { () => {} } fn main() { println!(hidden()); std::println!(visible_std()); core::println!(visible_core()); custom::println!(hidden_custom()); unknown!(hidden_unknown()); } | visible_std visible_core |
      | use std::fmt; extern crate core; fn main() { std::println!(one()); core::println!(two()); }                                                                                                      | one two                  |
      | fn main() { println!(format!(work())); }                                                                                                                                                         | work                     |
      | macro_rules! format { () => {} } fn main() { println!(format!(hidden())); }                                                                                                                      | nothing                  |
      | fn main() { println!({ macro_rules! format { () => {} } format!(hidden()) }); }                                                                                                                  | nothing                  |
      | fn main() { println!({ macro_rules! vec { () => {} } format!(vec![hidden()]) }); }                                                                                                               | nothing                  |
      | fn main() { println!({ macro_rules! format { () => {} } format!(hidden()) }); println!(format!(visible())); }                                                                                    | visible                  |

  Scenario: Nested checks use the selected origin subtree
    Given the Rust macro parser receives macro_rules! format { () => {} } fn main() { println!(format!(visible())); }
    When the Rust macro parser visits the full file
    Then the Rust macro parser exposes nothing
    When the Rust macro parser visits just the function subtree
    Then the Rust macro parser exposes visible

  Scenario: Reentrant visits do not change later visits
    Given the Rust macro parser receives fn main() { println!(visible()); }
    When the Rust macro parser visits a shadowed file during a standard macro visit
    Then the Rust macro parser exposes visible
