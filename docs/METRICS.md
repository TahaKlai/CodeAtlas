# Measuring the architecture

All counts describe the eligible parsed files. Use the JSON warnings and duplicate list to assess missing evidence. Metrics are review prompts. They cannot measure developer productivity or predict failures.

| Quantity | Definition |
|---|---|
| Physical lines | Rust str::lines count, including blank lines. A terminal newline adds no extra line. |
| Source lines | Unique rows touched by non-comment, nonempty leaf tokens. A row with code and a trailing comment counts in both sets. |
| Comment density | Rows touched by comment tokens divided by physical rows. Undefined for zero lines. |
| Classes and interfaces | Counted by declaration kind. The type total also includes supported enum, record and nested declarations. |
| Methods and attributes | Method declaration count excludes constructors. Fields count each declarator separately. See members for individual names. |
| Length | Inclusive last line minus first line plus one, including annotations within the declaration. |
| Parameters | Number of recognized signature parameters. Varargs count once. |
| Java cyclomatic complexity | Start each executable method or constructor at one. Add one per if, for, enhanced for, while, do, catch, conditional expression, case token, logical AND or logical OR. Skip nested types and lambdas. |
| Maximum Java nesting | Deepest simultaneous control constructs listed above, plus switch. Logical operators and individual case tokens add no levels. Else-if contributes as a nested if. |
| WMC | Sum of available Java method and constructor complexities. The dashboard uses a dash when none have bodies available. |
| Fan-in / fan-out | Counts of distinct incoming / outgoing internal type neighbors after collapsing repeated evidence. Self-references do not contribute. |
| Package Ca / Ce | Distinct other packages with incoming / outgoing edges. A TypeScript file serves as one module. |
| Instability I | Ce / (Ca + Ce). Isolated packages have undefined instability. |
| Abstractness A | Interfaces and explicitly abstract types divided by declared types in the package. |
| Distance D | Absolute value of A + I − 1. Undefined when I is undefined. |

In tests/metrics.rs an if containing a logical AND and a nested while yields complexity four and nesting two. A package with one incoming and one outgoing neighbor has I = 0.5 even when two fields refer to the same type.

## Rules

Architecture Rules applies strict greater-than tests. The initial limits are 10 decisions including the base path, 5 parameters, 4 nesting levels, 60 lines per method, 400 lines per type and 10 outgoing types. These are configurable defaults, not empirical thresholds. Boolean rules flag each internal edge of a cyclic component and direct controller-to-repository references. A single two-way cycle therefore produces two warnings.

Warnings include evidence and a review suggestion. Settings stay in session storage for the tab. No rules are written into the analyzed project. Java complexity is unavailable for TypeScript. Use source evidence for ambiguous, partially parsed or convention-based classifications.
