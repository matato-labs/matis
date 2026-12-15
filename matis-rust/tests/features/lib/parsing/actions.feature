@parsing @fast
Feature: Java receiver qualification

  Scenario: Positive patterns shadow imports only in the matching branch
    Given the Java action parser has an imported Cup and a shadowing declaration
      """
      import sample.Cup;
      class Example {
        void run(Object value) {
          if (value instanceof Taster Cup) {
            Cup.inspect();
            new Cup();
          } else {
            Cup.inspect();
          }
          Cup.inspect();
        }
      }
      """
    When the Java action parser resolves receivers and constructors
    Then the Java action parser reports these qualifications in source order
      | line | action      | qualified          |
      | 5    | Cup.inspect | -                  |
      | 6    | Cup         | sample.Cup         |
      | 8    | Cup.inspect | sample.Cup.inspect |
      | 10   | Cup.inspect | sample.Cup.inspect |

  Scenario: Enum constants shadow imports only inside the enum
    Given the Java action parser has an imported Cup and a shadowing declaration
      """
      import sample.Cup;
      enum Example {
        Cup;
        void inspect() {}
        void run() { Cup.inspect(); new Cup(); }
      }
      class Peer { void run() { Cup.inspect(); } }
      """
    When the Java action parser resolves receivers and constructors
    Then the Java action parser reports these qualifications in source order
      | line | action      | qualified          |
      | 5    | Cup.inspect | -                  |
      | 5    | Cup         | sample.Cup         |
      | 7    | Cup.inspect | sample.Cup.inspect |
