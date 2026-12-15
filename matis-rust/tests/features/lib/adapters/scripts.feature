@adapters @fast
Feature: Script imports, runtime call targets and receiver visibility

  Scenario: resolves package and source roots but not the plain child
    Given the script adapter has Python packages, a source root and a plain module with a child
    When the script adapter indexes imports
    Then the script adapter resolves package and source roots but not the plain child

  Scenario: keeps the alias and the unresolved target in order
    Given the script adapter has an aliased Python import followed by a missing module
    When the script adapter indexes imports
    Then the script adapter keeps the alias and the unresolved target in order

  Scenario: exposes only runtime aliases and default names to consumers
    Given the script adapter has default, duplicate, type-only and forwarded TypeScript exports
    When the script adapter indexes imports
    Then the script adapter exposes only runtime aliases and default names to consumers

  Scenario: preserves export order and repeats the aliased symbol
    Given the script adapter has a JavaScript namespace with an alias after two exports
    When the script adapter indexes imports
    Then the script adapter preserves export order and repeats the aliased symbol

  Scenario: Duplicate Python packages
    Given the script adapter has two Python packages named pkg
    When the script adapter indexes imports
    Then the script adapter leaves pkg unresolved

  Scenario Outline: Package attributes shadow child modules
    Given the script adapter has a Python child module and package statement "<source>"
    When the script adapter indexes imports
    Then the script adapter binds tools as a package attribute with <count> declarations

    Examples:
      | source | count |
      | def tools(): pass | 1 |
      | tools = object() | 0 |
      | import elsewhere as tools | 0 |

  Scenario: Annotations alone do not shadow child modules
    Given the script adapter has a Python child module and package statement "tools: object"
    When the script adapter indexes imports
    Then the script adapter imports the child namespace and its run function

  Scenario Outline: Source and emitted extensions
    Given a <language> file <path> exports run
    And the script adapter imports run from <specifier>
    When the script adapter resolves the import for JavaScript, TypeScript and TSX
    Then the script adapter binds run from <path> in all three languages

    Examples:
      | specifier | path | language |
      | ./tools.js | tools.ts | typescript |
      | ./tools.js | tools.tsx | tsx |
      | ./tools.jsx | tools.tsx | tsx |
      | ./tools.ts | tools.ts | typescript |
      | ./tools.tsx | tools.tsx | tsx |
      | ./tools.js | tools.js | javascript |
      | ./tools | tools.ts | typescript |
      | ./tools/index.js | tools/index.ts | typescript |

  Scenario Outline: Prefer exact paths and reject ambiguous or speculative substitutions
    Given the script adapter can see <files>
    When the script adapter resolves <specifier> from main.ts
    Then the adapter reports `<result>`

    Examples:
      | files | specifier | result |
      | tools.ts,tools.js | ./tools.js | tools.js |
      | tools.js,tools.js.ts,tools.ts | ./tools.js | none |
      | tools.ts,tools.tsx | ./tools.js | none |
      | tools.ts,tools.tsx | ./tools | none |
      | tools.ts | ./tools.jsx | none |
      | tools.ts | ./tools.json | none |
      | tools.ts | ./missing.js | none |
      | tools.ts | tools.js | none |
      | tools.ts | package/tools.js | none |
      | tools.py | ./tools.js | none |

  Scenario: Stable overload alias
    Given the metric adapter receives python source
      """
      from typing import overload as ov
      @ov
      def run(x: int): ...
      @ov
      def run(x: str): ...
      def run(x): return x
      """
    When the script adapter selects runtime declarations of run
    Then the script adapter selects only the last "def run" declaration

  Scenario: Repeated method
    Given the metric adapter receives javascript source
      """
      class C { run() { return 1; } run() { return 2; } }
      """
    When the script adapter selects runtime declarations of run
    Then the script adapter selects only the last "run()" declaration

  Scenario: Overload signatures before a body
    Given the metric adapter receives typescript source
      """
      function run(x: string): void;
      function run(x: number): void;
      function run(x: unknown) {}
      """
    When the script adapter selects runtime declarations of run
    Then the script adapter selects only the last "function run" declaration

  Scenario: No runtime implementation
    Given the metric adapter receives python source
      """
      from typing import overload
      @overload
      def run(x): ...
      """
    When the script adapter selects runtime declarations of run
    Then the script adapter selects no declaration

  Scenario: Duplicate definitions
    Given the metric adapter receives python source
      """
      def run(x): pass
      def run(x): pass
      """
    When the script adapter selects runtime declarations of run
    Then the script adapter selects no declaration

  Scenario: Reassigned overload
    Given the metric adapter receives python source
      """
      from typing import overload
      overload = replacement
      @overload
      def run(x): ...
      def run(x): pass
      """
    When the script adapter selects runtime declarations of run
    Then the script adapter selects no declaration

  Scenario: Reassigned typing member
    Given the metric adapter receives python source
      """
      import typing
      typing.overload = replacement
      @typing.overload
      def run(x): ...
      def run(x): pass
      """
    When the script adapter selects runtime declarations of run
    Then the script adapter selects no declaration

  Scenario: Unrelated decorator
    Given the metric adapter receives python source
      """
      from elsewhere import overload
      @overload
      def run(x): ...
      def run(x): pass
      """
    When the script adapter selects runtime declarations of run
    Then the script adapter selects no declaration

  Scenario: Signature alone
    Given the metric adapter receives typescript source
      """
      function run(x: string): void;
      """
    When the script adapter selects runtime declarations of run
    Then the script adapter selects no declaration

  Scenario: Static body and instance signature
    Given the metric adapter receives typescript source
      """
      class C { run(x: string): void; static run(x: unknown) {} }
      """
    When the script adapter selects runtime declarations of run
    Then the script adapter selects no declaration

  Scenario: Static and instance bodies
    Given the metric adapter receives javascript source
      """
      class C { run() {} static run() {} }
      """
    When the script adapter selects runtime declarations of run
    Then the script adapter selects no declaration

  Scenario: Getter and method
    Given the metric adapter receives javascript source
      """
      class C { get run() {} run() {} }
      """
    When the script adapter selects runtime declarations of run
    Then the script adapter selects no declaration

  Scenario: Python inheritance
    Given the metric adapter receives python source
      """
      class Base:
       def run(self): pass
      class Child(Base): pass
      """
    When the script adapter checks the inherited run method
    Then the script adapter marks the receiver as usable: true

  Scenario: Aliased Python member overwrite
    Given the metric adapter receives python source
      """
      class Base:
       def __init__(me):
        alias = me
        alias.run = other
       def run(self): pass
      class Child(Base):
       def run(self): pass
      """
    When the script adapter checks the inherited run method
    Then the script adapter marks the receiver as usable: false

  Scenario: JavaScript inheritance
    Given the metric adapter receives javascript source
      """
      class Base { run() {} }
      class Child extends Base {}
      """
    When the script adapter checks the inherited run method
    Then the script adapter marks the receiver as usable: true

  Scenario: Own field
    Given the metric adapter receives javascript source
      """
      class Base { run() {} }
      class Child extends Base { run = other; }
      """
    When the script adapter checks the inherited run method
    Then the script adapter marks the receiver as usable: false

  Scenario: Computed alias write
    Given the metric adapter receives javascript source
      """
      class Base { constructor() { const alias = this; alias[key] = value; } run() {} }
      class Child extends Base {}
      """
    When the script adapter checks the inherited run method
    Then the script adapter marks the receiver as usable: false

  Scenario: Prototype mutation
    Given the metric adapter receives javascript source
      """
      class Base { run() {} }
      class Child extends Base {}
      const proto = Child.prototype; Object.assign(proto, changes);
      """
    When the script adapter checks the inherited run method
    Then the script adapter marks the receiver as usable: false

  Scenario: Instance owner
    Given the metric adapter receives python source
      """
      class C:
       def run(self): pass
       def caller(self):
        self.run()
      """
    When the Python adapter selects self.run
    Then the script adapter marks the receiver as usable: true

  Scenario: Static method
    Given the metric adapter receives python source
      """
      class C:
       def run(self): pass
       @staticmethod
       def caller(self):
        self.run()
      """
    When the Python adapter selects self.run
    Then the script adapter marks the receiver as usable: false

  Scenario: Class method
    Given the metric adapter receives python source
      """
      class C:
       def run(self): pass
       @classmethod
       def caller(self):
        self.run()
      """
    When the Python adapter selects self.run
    Then the script adapter marks the receiver as usable: false

  Scenario: Reassigned self
    Given the metric adapter receives python source
      """
      class C:
       def run(self): pass
       def caller(self):
        self = other
        self.run()
      """
    When the Python adapter selects self.run
    Then the script adapter marks the receiver as usable: false

  Scenario: Nested arrow retains this
    Given the metric adapter receives javascript source
      """
      class C { run() {} caller() { const f = () => this.run(); } }
      """
    When the JavaScript adapter checks the implicit receiver of this.run
    Then the script adapter marks the receiver as usable: true

  Scenario: Nested function changes this
    Given the metric adapter receives javascript source
      """
      class C { run() {} caller() { function f() { this.run(); } } }
      """
    When the JavaScript adapter checks the implicit receiver of this.run
    Then the script adapter marks the receiver as usable: false

  Scenario: Comprehension and method boundaries
    Given the metric adapter receives python source
      """
      class C:
       x = 1
       values = [x for x in range(x)]
       def f(self):
        return x
      """
    When the adapter indexes callable syntax
    Then the Python adapter sees the class only in the comprehension iterable, outside the comprehension scope
