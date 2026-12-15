@resolution @fast
Feature: Receiver aliases preserve complete path components
  Scenario Outline: Prefix substitution can cross cycles and intermediate paths
    Given receiver aliases are <equations>
    When receiver alias lookup compares <source> with <target>
    Then receiver alias reachability is <reachable>

    Examples: Self expansion where deep means x followed by 4096 field components
      | equations | source | target  | reachable |
      | x=x.field | x      | deep    | true      |
      | x=x.field | deep   | x       | true      |
      | x=x.field | x      | x.other | false     |

    Examples: Branching cycles
      | equations                  | source | target      | reachable |
      | x=y.a, y=x.b, x=x.c, y=y.d | x      | x.b.a.b.a   | true      |
      | x=y.a, y=x.b, x=x.c, y=y.d | x      | y.a.c       | true      |
      | x=y.a, y=x.b, x=x.c, y=y.d | x      | unrelated.a | false     |

    Examples: Substitution respects component boundaries in both directions
      | equations                   | source           | target         | reachable |
      | alias=root, other=alias.dep | root.dep.child   | other.child    | true      |
      | alias=root, other=alias.dep | other.child      | root.dep.child | true      |
      | alias=root, other=alias.dep | rooted.dep.child | other.child    | false     |
      | alias=root, other=alias.dep | root.dep.child   | other.children | false     |

    Examples: Intermediate paths and literal components
      | equations                | source      | target             | reachable |
      | y=x.a, y=z.c             | x.a.b       | z.c.b              | true      |
      | x=y.a, x=z.b             | y.a.c       | z.b.c              | true      |
      | alias=x.run, alias=y.run | x.run       | y.run              | true      |
      | alias=x.run, alias=y.run | x           | y                  | false     |
      | alias=factory(a.b)       | alias.child | factory(a.b).child | true      |
      | alias=pkg::Type          | alias.child | pkg::Type.child    | true      |

  Scenario Outline: Finite aliases agree with exhaustive substitution
    Given receiver aliases are <equations>
    When receiver aliases expand from <source>
    Then receiver alias lookup matches explicit expansion including absent paths

    Examples:
      | equations               | source |
      | absent                  | a.b    |
      | a=b                     | a.c    |
      | a=b.c, b=d.e, f=d.e.c   | a.g    |
      | a=b.c, a=b.d            | a.e    |
      | a=b, b=c, c=a           | a.c    |
      | a=b.c, d=b.c.e, e=d.f   | a.e.f  |
