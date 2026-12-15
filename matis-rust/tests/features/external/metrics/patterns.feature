@metrics @fast
Feature: Resolve calls without mistaking local bindings for declared functions

  Scenario: Loop and conditional captures apply only inside their binding regions
    Given the metrics rust source has annotated calls
      """
      fn target() {}
      fn run() {
          target(); // expect: target
          for target in [|| {}] {
              target(); // expect: external
          }
          target(); // expect: target
          for (target, _) in [(|| {}, 0)] {
              target(); // expect: external
          }
          if let Some(target) = Some(|| {}) {
              target(); // expect: external
          } else {
              target(); // expect: target
          }
          target(); // expect: target
          while let Some(target) = Some(|| {}) {
              target(); // expect: external
          }
          target(); // expect: target
          for target in {
              target(); // expect: target
              [|| {}]
          } {
              target(); // expect: external
          }
          if let Some(target) = {
              target(); // expect: target
              Some(|| {})
          } {
              target(); // expect: external
          }
      }
      """
    When metrics resolves the annotated calls
    Then each annotated metrics call has exactly its indicated target

  Scenario: Macro captures hide functions in if let
    Given the metrics rust source has annotated calls
      """
      fn target() -> i32 { 1 }
      fn run() {
          target(); // expect: target
          println!("{:?}", {
              if let Some(target) = Some(|| 2) {
                  target() // expect: external
              } else { 0 }
          });
          target(); // expect: target
          println!("{}", {
              target() // expect: target
          });
      }
      """
    When metrics resolves the annotated calls
    Then each annotated metrics call has exactly its indicated target

  Scenario: Macro captures hide functions in while let
    Given the metrics rust source has annotated calls
      """
      fn target() -> i32 { 1 }
      fn run() {
          target(); // expect: target
          println!("{:?}", {
              while let Some(target) = Some(|| 2) {
                  target(); // expect: external
                  break; }
          });
          target(); // expect: target
          println!("{}", {
              target() // expect: target
          });
      }
      """
    When metrics resolves the annotated calls
    Then each annotated metrics call has exactly its indicated target

  Scenario: Macro captures hide functions in a let chain
    Given the metrics rust source has annotated calls
      """
      fn target() -> i32 { 1 }
      fn run() {
          target(); // expect: target
          println!("{:?}", {
              if let Some(target) = Some(|| 2) && {
                  target() == 2 // expect: external
              } {
                  target() // expect: external
              } else { 0 }
          });
          target(); // expect: target
          println!("{}", {
              target() // expect: target
          });
      }
      """
    When metrics resolves the annotated calls
    Then each annotated metrics call has exactly its indicated target

  Scenario: Macro captures hide functions in the else branch
    Given the metrics rust source has annotated calls
      """
      fn target() -> i32 { 1 }
      fn run() {
          target(); // expect: target
          println!("{:?}", {
              if let Some(target) = Some(|| 2) {
                  target() // expect: external
              } else {
                  target() // expect: external
              }
          });
          target(); // expect: target
          println!("{}", {
              target() // expect: target
          });
      }
      """
    When metrics resolves the annotated calls
    Then each annotated metrics call has exactly its indicated target

  Scenario: Macro captures hide functions in nested macros
    Given the metrics rust source has annotated calls
      """
      fn target() -> i32 { 1 }
      fn run() {
          target(); // expect: target
          println!("{:?}", {
              if let Some(target) = Some(|| 2) {
                  println!("{}", {
                      target() // expect: external
                  });
              0 } else { 0 }
          });
          target(); // expect: target
          println!("{}", {
              target() // expect: target
          });
      }
      """
    When metrics resolves the annotated calls
    Then each annotated metrics call has exactly its indicated target

  Scenario: Macro record captures hide functions in if let
    Given the metrics rust source has annotated calls
      """
      fn target() -> i32 { 1 }
      struct Record { target: fn() -> i32 }
      fn run(record: Record) {
          target(); // expect: target
          println!("{:?}", {
              if let Record { target } = record {
                  target() // expect: external
              } else { 0 }
          });
          target(); // expect: target
      }
      """
    When metrics resolves the annotated calls
    Then each annotated metrics call has exactly its indicated target

  Scenario: Macro record captures hide functions in declarations
    Given the metrics rust source has annotated calls
      """
      fn target() -> i32 { 1 }
      struct Record { target: fn() -> i32 }
      fn run(record: Record) {
          target(); // expect: target
          println!("{:?}", {
              let Record { target } = record;
                  target() // expect: external
          });
          target(); // expect: target
      }
      """
    When metrics resolves the annotated calls
    Then each annotated metrics call has exactly its indicated target

  Scenario: Match captures cover guards but not other arms
    Given the metrics rust source has annotated calls
      """
      fn target() -> bool { true }
      fn Some() {}
      struct Record { field: fn() }
      fn run(value: Option<fn()>) {
          match value {
              Some(target) if target() => { // expect: external
                  target(); // expect: external
                  Some(); // expect: Some
              },
              None => {
                  target(); // expect: target
              }
          }
          match (Record { field: || {} }) {
              Record { field: target } => {
                  target(); // expect: external
              }
          }
          target(); // expect: target
      }
      """
    When metrics resolves the annotated calls
    Then each annotated metrics call has exactly its indicated target

  Scenario: Shorthand and chained conditions respect scope
    Given the metrics rust source has annotated calls
      """
      fn target() -> bool { true }
      struct Record { target: fn() }
      fn run(record: Record) {
          match record {
              Record { target } => {
                  target(); // expect: external
              }
          }
          if let Some(target) = Some(|| true) && {
              target() // expect: external
          } {
              target(); // expect: external
          } else {
              target(); // expect: target
          }
          target(); // expect: target
      }
      """
    When metrics resolves the annotated calls
    Then each annotated metrics call has exactly its indicated target

  Scenario: Constructors and field names do not bind parameters
    Given the metrics rust source has annotated calls
      """
      fn target() {}
      fn Some() {}
      fn field() {}
      struct Record { field: fn() }
      fn run() {
          {
              let Some(target) = Some(|| {}) else { return };
              target(); // expect: external
              Some(); // expect: Some
          }
          {
              let Record { field: target } = Record { field: || {} };
              target(); // expect: external
              field(); // expect: field
          }
          target(); // expect: target
      }
      fn parameter(Record { field: target }: Record) {
          target(); // expect: external
          field(); // expect: field
      }
      """
    When metrics resolves the annotated calls
    Then each annotated metrics call has exactly its indicated target

  Scenario: Python captures stay local to their function
    Given the metrics python source has annotated calls
      """
      def target(): pass
      def run(value):
          match value:
              case target:
                  target() # expect: external
          target() # expect: external
      def other():
          target() # expect: target
      """
    When metrics resolves the annotated calls
    Then each annotated metrics call has exactly its indicated target

  Scenario Outline: Python match pattern <pattern> resolves target as <binding>
    Given the metrics python source has annotated calls
      """
      def target(): pass
      class C: pass
      def run(value):
          match value:
              case <pattern>:
                  target() # expect: <binding>
      """
    When metrics resolves the annotated calls
    Then each annotated metrics call has exactly its indicated target

    Examples:
      | pattern                  | binding  |
      | [target, *rest]          | external |
      | {'key': target, **rest}  | external |
      | C(field=target)          | external |
      | C(target)                | external |
      | _ as target              | external |
      | [target] \| (target,)    | external |
      | ns.target                | target   |
      | C()                      | target   |
      | target()                 | target   |
      | {'target': other}        | target   |
      | _                        | target   |
      | C(target=other)          | target   |

  Scenario: Generic calls resolve functions and methods unless shadowed
    Given the metrics rust source has annotated calls
      """
      fn target<T>() {}
      struct C;
      impl C {
          fn hit<T>(&self) {}
          fn make<T>() {}
      }
      fn run() {
          target::<i32>(); // expect: target
          C::make::<i32>(); // expect: make
          let value = C {};
          value.hit::<i32>(); // expect: hit
          missing::<i32>(); // expect: external
      }
      fn shadow(target: fn()) {
          target::<i32>(); // expect: external
      }
      """
    When metrics resolves the annotated calls
    Then each annotated metrics call has exactly its indicated target

  Scenario: Rebinding a method with spaces
    Given the metrics python source has annotated calls
      """
      class C:
          @staticmethod
          def hit(): pass
      def replacement(): pass
      C . hit = replacement
      C.hit() # expect: external
      """
    When metrics resolves the annotated calls
    Then each annotated metrics call has exactly its indicated target

  Scenario: Rebinding a method with tabs
    Given the metrics python source has annotated calls
      """
      class C:
          @staticmethod
          def hit(): pass
      def replacement(): pass
      C	.	hit = replacement
      C.hit() # expect: external
      """
    When metrics resolves the annotated calls
    Then each annotated metrics call has exactly its indicated target

  Scenario: Rebinding a method with mixed whitespace
    Given the metrics python source has annotated calls
      """
      class C:
          @staticmethod
          def hit(): pass
      def replacement(): pass
      C	. hit = replacement
      C.hit() # expect: external
      """
    When metrics resolves the annotated calls
    Then each annotated metrics call has exactly its indicated target

  Scenario: Writing a similarly named attribute leaves the method intact
    Given the metrics python source has annotated calls
      """
      class C:
          @staticmethod
          def hit(): pass
      C.hitter = replacement
      C.hit() # expect: hit
      """
    When metrics resolves the annotated calls
    Then each annotated metrics call has exactly its indicated target
