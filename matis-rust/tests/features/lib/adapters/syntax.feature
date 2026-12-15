@adapters @fast
Feature: Language-specific input counts, decisions and call targets

  Scenario: only the dedicated Java policy counts the wildcard match arm
    Given the metric adapter receives rust source
      """
      fn f(x: i32) { match x { _ => (), 1 => () } }
      """
    When the metric adapter parses the source
    Then only the dedicated Java policy counts the wildcard match arm

  Scenario: the Java adapter counts the explicit case and logical operator but not default
    Given the metric adapter receives java source
      """
      class A { void f(int x) { switch(x) { case 1: break; default: break; } if (x > 0 && x < 3) {} } }
      """
    When the metric adapter parses the source
    Then the Java adapter counts the explicit case and logical operator but not default

  Scenario: the Go adapter counts three grouped and variadic inputs and two unnamed inputs
    Given the metric adapter receives go source
      """
      package p
      func f(a, b int, rest ...string) {}
      func g(int, string) {}
      """
    When the metric adapter parses the source
    Then the Go adapter counts three grouped and variadic inputs and two unnamed inputs

  Scenario: the Go adapter treats only the address of Box as a constructor
    Given the metric adapter receives go source
      """
      package p
      func f() { _ = &Box{}; _ = *x; _ = Box{} }
      """
    When the metric adapter parses the source
    Then the Go adapter treats only the address of Box as a constructor

  Scenario: the Java adapter excludes the receiver and counts the single lambda input
    Given the metric adapter receives java source
      """
      class A { void f(A this, int x, String... rest) {} void g() { F f = x -> x; } }
      """
    When the metric adapter parses the source
    Then the Java adapter excludes the receiver and counts the single lambda input

  Scenario: the Java adapter resolves the Box constructor and the run reference on Box
    Given the metric adapter receives java source
      """
      class A { void f() { new Box(); F f = Box::run; } }
      """
    When the metric adapter parses the source
    Then the Java adapter resolves the Box constructor and the run reference on Box

  Scenario: the script adapter recognizes a type-only import and excludes this from arrow inputs
    Given the metric adapter receives typescript source
      """
      import {type Foo, type Bar} from './a';
      const f = (this: Foo, x: number) => x;
      """
    When the metric adapter parses the source
    Then the script adapter recognizes a type-only import and excludes this from arrow inputs

  Scenario: the Kotlin adapter distinguishes explicit, empty and implicit lambda inputs
    Given the metric adapter receives kotlin source
      """
      fun f(a: Int, b: String = "x") {}
      val a = { x: Int, (y, z) -> x }
      val b = { -> 1 }
      val c = { it }
      """
    When the metric adapter parses the source
    Then the Kotlin adapter distinguishes explicit, empty and implicit lambda inputs

  Scenario: the Kotlin adapter counts one alternative and only the increment writes x
    Given the metric adapter receives kotlin source
      """
      fun f(x: Int) { if (x > 0) {} else if (x < 0) {}
      !x
      x++
      }
      """
    When the metric adapter parses the source
    Then the Kotlin adapter counts one alternative and only the increment writes x

  Scenario: the Python adapter excludes self and separators and counts only the non-wildcard case
    Given the metric adapter receives python source
      """
      class C:
       def f(self, x, /, *, y): pass
       @staticmethod
       def g(x): pass
      match x:
       case _: pass
       case 1: pass
      """
    When the metric adapter parses the source
    Then the Python adapter excludes self and separators and counts only the non-wildcard case

  Scenario: the Python adapter retains both imports in order with only overload aliased
    Given the metric adapter receives python source
      """
      from typing import overload as ov, Any
      """
    When the metric adapter parses the source
    Then the Python adapter retains both imports in order with only overload aliased

  Scenario: the TypeScript adapter counts two callable inputs and leaves the value property unmeasured
    Given the metric adapter receives typescript source
      """
      interface API { run: (this: API, x: number, y?: string) => void; value: string }
      """
    When the metric adapter parses the source
    Then the TypeScript adapter counts two callable inputs and leaves the value property unmeasured

  Scenario: the Rust adapter decodes the direct path and ignores conditional attributes
    Given the metric adapter receives rust source
      """
      #[path = "dir\x2ffile.rs"] // allowed
      #[cfg_attr(test, path = "wrong.rs")]
      #[inline]
      mod value;
      """
    When the metric adapter parses the source
    Then the Rust adapter decodes the direct path and ignores conditional attributes

  Scenario: the Rust adapter accepts Unicode 16 names and aliases but rejects loose spelling
    Given the metric adapter receives rust source
      """
      #[path = "\N{SNOWMAN}\N{BYTE ORDER MARK}.rs"] mod valid;
      #[path = "\N{Black_Star}.rs"] mod loose;
      #[path = "\N{KAWI SIGN REPHA}.rs"] mod newer;
      """
    When the metric adapter parses the source
    Then the Rust adapter accepts Unicode 16 names and aliases but rejects loose spelling

  Scenario: the Rust adapter counts two and zero inputs without self, comments or attributes
    Given the metric adapter receives rust source
      """
      impl A { fn f(&self, /* c */ #[cfg(test)] x: i32, y: i32) {} fn g(self) {} }
      """
    When the metric adapter parses the source
    Then the Rust adapter counts two and zero inputs without self, comments or attributes

  Scenario: the Rust adapter counts only the guarded wildcard
    Given the metric adapter receives rust source
      """
      fn f(x: i32) { match x { _ if true => 1, _ => 2 } }
      """
    When the metric adapter parses the source
    Then the Rust adapter counts only the guarded wildcard

  Scenario: the Elixir adapter adds one pipeline input even to a bare identifier
    Given the metric adapter receives elixir source
      """
      x |> run(1)
      x |> run
      run()
      """
    When the metric adapter parses the source
    Then the Elixir adapter adds one pipeline input even to a bare identifier

  Scenario: the Elixir adapter excludes fallback and anonymous clauses from decisions
    Given the metric adapter receives elixir source
      """
      case x do
       _ -> 0
       _ when true -> 1
      end
      cond do
       x -> 1
       true -> 0
      end
      fn x -> x end
      """
    When the metric adapter parses the source
    Then the Elixir adapter excludes fallback and anonymous clauses from decisions

  Scenario: the Elixir adapter measures zero, two and one inputs but rejects inconsistent clauses
    Given the metric adapter receives elixir source
      """
      def zero, do: 0
      def f(x, y) when x > 0, do: y
      fn x -> x; y -> y end
      fn x -> x; x,y -> y end
      """
    When the metric adapter parses the source
    Then the Elixir adapter measures zero, two and one inputs but rejects inconsistent clauses

  Scenario: the Elixir adapter treats only alias and import as imports
    Given the metric adapter receives elixir source
      """
      alias A.B
      import C
      require D
      use E
      """
    When the metric adapter parses the source
    Then the Elixir adapter treats only alias and import as imports

  Scenario: the generic adapter unwraps nested parentheses to the identifier and preserves absence
    Given the metric adapter receives javascript source
      """
      ((x))();
      """
    When the metric adapter parses the source
    Then the generic adapter unwraps nested parentheses to the identifier and preserves absence

  Scenario: the parameter adapter counts two inputs and leaves missing headers unmeasured
    Given the metric adapter receives java source
      """
      class A { void f(int a, /* skip */ int b) {} }
      """
    When the metric adapter parses the source
    Then the parameter adapter counts two inputs and leaves missing headers unmeasured

  Scenario: the parameter adapter leaves malformed headers unmeasured
    Given the metric adapter receives java source
      """
      class A { void f(int a, int) {} }
      """
    When the metric adapter parses the source
    Then the parameter adapter leaves malformed headers unmeasured

  Scenario: the fallback adapter recognizes two Elixir scopes and one decision
    Given the metric adapter receives elixir source
      """
      defmodule Demo do
       def f(x), do: if(x, do: 1, else: 0)
      end
      """
    When the metric adapter parses the source
    Then the fallback adapter recognizes two Elixir scopes and one decision

  Scenario: the fallback adapter recognizes the Kotlin function body and one alternative
    Given the metric adapter receives kotlin source
      """
      fun f(x: Int) { if (x > 0) {} else if (x < 0) {} }
      """
    When the metric adapter parses the source
    Then the fallback adapter recognizes the Kotlin function body and one alternative

  Scenario: Parameter dispatch for java
    Given the metric adapter receives java source
      """
      class A { void f(int x) {} }
      """
    When the metric adapter parses the source
    Then the java metric adapter counts one input for method_declaration but Lua has no count

  Scenario: Parameter dispatch for kotlin
    Given the metric adapter receives kotlin source
      """
      fun f(x: Int) {}
      """
    When the metric adapter parses the source
    Then the kotlin metric adapter counts one input for function_declaration but Lua has no count

  Scenario: Parameter dispatch for go
    Given the metric adapter receives go source
      """
      package p
      func f(x int) {}
      """
    When the metric adapter parses the source
    Then the go metric adapter counts one input for function_declaration but Lua has no count

  Scenario: Parameter dispatch for python
    Given the metric adapter receives python source
      """
      def f(x): pass
      """
    When the metric adapter parses the source
    Then the python metric adapter counts one input for function_definition but Lua has no count

  Scenario: Parameter dispatch for rust
    Given the metric adapter receives rust source
      """
      fn f(x: i32) {}
      """
    When the metric adapter parses the source
    Then the rust metric adapter counts one input for function_item but Lua has no count

  Scenario: Parameter dispatch for elixir
    Given the metric adapter receives elixir source
      """
      def f(x), do: x
      """
    When the metric adapter parses the source
    Then the elixir metric adapter counts one input for call but Lua has no count

  Scenario: Parameter dispatch for javascript
    Given the metric adapter receives javascript source
      """
      function f(x) {}
      """
    When the metric adapter parses the source
    Then the javascript metric adapter counts one input for function_declaration but Lua has no count

  Scenario: Parameter dispatch for jsx
    Given the metric adapter receives jsx source
      """
      function f(x) {}
      """
    When the metric adapter parses the source
    Then the jsx metric adapter counts one input for function_declaration but Lua has no count

  Scenario: Parameter dispatch for typescript
    Given the metric adapter receives typescript source
      """
      function f(x: number) {}
      """
    When the metric adapter parses the source
    Then the typescript metric adapter counts one input for function_declaration but Lua has no count

  Scenario: Parameter dispatch for tsx
    Given the metric adapter receives tsx source
      """
      function f(x: number) {}
      """
    When the metric adapter parses the source
    Then the tsx metric adapter counts one input for function_declaration but Lua has no count
