@parsing @fast
Feature: Call selection and reference evidence

  Scenario: Nested Python calls and constructors
    Given the parser receives python source
      """
      def run():
          service.brew(inner())
          Factory()
      """
    When the parser extracts call evidence
    Then the parser reports exactly these calls in order
      | evidence              | name    | qualifier | bare  | relationship |
      | service.brew(inner()) | brew    | service   | false | CALLS        |
      | inner()               | inner   | -         | true  | CALLS        |
      | Factory()             | Factory | -         | true  | CALLS        |

  Scenario: Go calls preserve receiver spelling
    Given the parser receives go source
      """
      package coffee
      func run() { service.Brew(inner()); Factory() }
      """
    When the parser extracts call evidence
    Then the parser reports exactly these calls in order
      | evidence              | name    | qualifier | bare  | relationship |
      | service.Brew(inner()) | Brew    | service   | false | CALLS        |
      | inner()               | inner   | -         | true  | CALLS        |
      | Factory()             | Factory | -         | true  | CALLS        |

  Scenario: Java method and constructor references
    Given the parser receives java source
      """
      class Coffee { void run() { service.brew(inner()); new Cup(); Object a = Coffee::brew; Object b = Cup::new; } }
      """
    When the parser extracts call evidence
    Then the parser reports exactly these calls in order
      | evidence              | name  | qualifier | bare  | relationship |
      | service.brew(inner()) | brew  | service   | false | CALLS        |
      | inner()               | inner | -         | true  | CALLS        |
      | new Cup()             | Cup   | -         | true  | CALLS        |
      | Coffee::brew          | brew  | Coffee    | false | REFERENCES   |
      | Cup::new              | new   | Cup       | false | REFERENCES   |

  Scenario: Kotlin bound and bare references
    Given the parser receives kotlin source
      """
      fun run() { service.brew(inner()); Cup(); val a = Coffee::brew; val b = ::helper }
      """
    When the parser extracts call evidence
    Then the parser reports exactly these calls in order
      | evidence              | name   | qualifier | bare  | relationship |
      | service.brew(inner()) | brew   | service   | false | CALLS        |
      | inner()               | inner  | -         | true  | CALLS        |
      | Cup()                 | Cup    | -         | true  | CALLS        |
      | Coffee::brew          | brew   | Coffee    | false | REFERENCES   |
      | ::helper              | helper | -         | true  | REFERENCES   |

  Scenario Outline: Script imports, constructors and chained calls in <language>
    Given the parser receives <language> source
      """
      const dep = require('coffee'); service.brew(inner()); new cups.Cup(); factory()();
      """
    When the parser extracts call evidence
    Then the parser reports exactly these calls in order
      | evidence              | name      | qualifier | bare  | relationship |
      | require('coffee')     | require   | -         | true  | CALLS        |
      | service.brew(inner()) | brew      | service   | false | CALLS        |
      | inner()               | inner     | -         | true  | CALLS        |
      | new cups.Cup()        | Cup       | cups      | false | CALLS        |
      | factory()()           | factory() | -         | false | CALLS        |
      | factory()             | factory   | -         | true  | CALLS        |

    Examples:
      | language   |
      | javascript |
      | typescript |
      | tsx        |

  Scenario: Ignore intrinsic and hyphenated JSX tags in javascript
    Given the parser receives javascript source
      """
      const view = <><Card><Child /></Card><Éclair /><éclair /><_Private /><$Widget /><cards.lower /><ui.cards.Cup /><div /><my-widget /><Upper-tag /></>;
      """
    When the parser extracts call evidence
    Then the parser reports exactly these calls in order
      | evidence     | name     | qualifier | bare  | relationship |
      | Card         | Card     | -         | true  | REFERENCES   |
      | Child        | Child    | -         | true  | REFERENCES   |
      | Éclair       | Éclair   | -         | true  | REFERENCES   |
      | éclair       | éclair   | -         | true  | REFERENCES   |
      | _Private     | _Private | -         | true  | REFERENCES   |
      | $Widget      | $Widget  | -         | true  | REFERENCES   |
      | cards.lower  | lower    | cards     | false | REFERENCES   |
      | ui.cards.Cup | Cup      | ui.cards  | false | REFERENCES   |

  Scenario: Ignore intrinsic and hyphenated JSX tags in tsx
    Given the parser receives tsx source
      """
      const view = <><Card><Child /></Card><Éclair /><éclair /><_Private /><$Widget /><cards.lower /><ui.cards.Cup /><div /><my-widget /><Upper-tag /></>;
      """
    When the parser extracts call evidence
    Then the parser reports exactly these calls in order
      | evidence     | name     | qualifier | bare  | relationship |
      | Card         | Card     | -         | true  | REFERENCES   |
      | Child        | Child    | -         | true  | REFERENCES   |
      | Éclair       | Éclair   | -         | true  | REFERENCES   |
      | éclair       | éclair   | -         | true  | REFERENCES   |
      | _Private     | _Private | -         | true  | REFERENCES   |
      | $Widget      | $Widget  | -         | true  | REFERENCES   |
      | cards.lower  | lower    | cards     | false | REFERENCES   |
      | ui.cards.Cup | Cup      | ui.cards  | false | REFERENCES   |

  Scenario: Elixir guards, bodies and pipelines exclude declaration heads
    Given the parser receives elixir source
      """
      defmodule Coffee do
        alias Coffee.Tools
        import Tools
        use Plug
        require Logger
        def brew(x \\ default_value()) when is_binary(x) do
          if ready(), do: serve()
          unless done(), do: wait()
          case input() do
            _ -> inspect()
          end
          cond do
            allowed() -> choose()
          end
          with y <- fetch(), do: finish(y)
          for y <- items(), do: map(y)
          receive do
            _ -> handle()
          end
          try do
            attempt()
          after
            cleanup()
          end
          x |> prepare |> Tools.remote |> pour() |> Tools.finish()
          x |> (not_a_call)
          x |> :not_a_call
        end
        defp private_head(), do: private_body()
        defmacro macro_head(x), do: x
        defmacrop private_macro_head(x), do: x
        defguard guard_head(x) when is_atom(x)
        defguardp private_guard_head(x) when is_list(x)
        defdelegate delegated_head(x), to: Tools
      end
       defprotocol Brewable do
         def protocol_head(x)
       end
       defimpl Brewable, for: Cup do
         def protocol_head(x), do: implemented(x)
       end
      """
    When the parser extracts call evidence
    Then the parser reports exactly these calls in order
      | evidence       | name         | qualifier | bare  | relationship |
      | is_binary(x)   | is_binary    | -         | true  | CALLS        |
      | ready()        | ready        | -         | true  | CALLS        |
      | serve()        | serve        | -         | true  | CALLS        |
      | done()         | done         | -         | true  | CALLS        |
      | wait()         | wait         | -         | true  | CALLS        |
      | input()        | input        | -         | true  | CALLS        |
      | inspect()      | inspect      | -         | true  | CALLS        |
      | allowed()      | allowed      | -         | true  | CALLS        |
      | choose()       | choose       | -         | true  | CALLS        |
      | fetch()        | fetch        | -         | true  | CALLS        |
      | finish(y)      | finish       | -         | true  | CALLS        |
      | items()        | items        | -         | true  | CALLS        |
      | map(y)         | map          | -         | true  | CALLS        |
      | handle()       | handle       | -         | true  | CALLS        |
      | attempt()      | attempt      | -         | true  | CALLS        |
      | cleanup()      | cleanup      | -         | true  | CALLS        |
      | prepare        | prepare      | -         | true  | CALLS        |
      | Tools.remote   | remote       | Tools     | false | CALLS        |
      | pour()         | pour         | -         | true  | CALLS        |
      | Tools.finish() | finish       | Tools     | false | CALLS        |
      | private_body() | private_body | -         | true  | CALLS        |
      | is_atom(x)     | is_atom      | -         | true  | CALLS        |
      | is_list(x)     | is_list      | -         | true  | CALLS        |
      | implemented(x) | implemented  | -         | true  | CALLS        |
