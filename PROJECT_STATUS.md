# CodeAtlas handoff

Public repository [TahaKlai/CodeAtlas](https://github.com/TahaKlai/CodeAtlas), main. Initial Java CLI milestone, pre-release.

| Commit | Verified functionality |
|---|---|
| 43521d7 | Tree-sitter extraction, Unicode, malformed input and filtered discovery |
| 0a620bb | Type resolution, iterative Tarjan, DFS and reverse BFS |
| 3007473 | Export and impact integration tests, [Windows and Linux CI](https://github.com/TahaKlai/CodeAtlas/actions/runs/51663478989) |
| 86c4775 | Depth guard and Unix symlink test |
| 120df06 | [Repeated benchmarks](BENCHMARKS.md) through 5,000 files |

Windows local verification passed formatting, strict Clippy, eight integration tests and cargo bench. Graph tests include all four-vertex digraphs and 100,000 vertices. Check [latest CI](https://github.com/TahaKlai/CodeAtlas/actions) after changes. Workspace reached about 609 MiB including local compiler outputs during development. No toolchain installation. See README for commands.

Next prioritize scope-aware binding, module and package graphs, dedicated parser unit tests and a labeled Java corpus. Review [limitations](ARCHITECTURE.md) before any release. No stable release or frontend yet.

## Interview practice

1. **Why own extracted names?** Tree-sitter nodes borrow a syntax tree. Owned names survive dropping that tree and allow independent parallel parsing.
2. **Why two stacks for Tarjan?** DFS frames remember suspended work. The active stack retains vertices awaiting an SCC assignment even after their DFS frames finish.
3. **Why reverse BFS?** A dependency points from consumer to provider. Walking incoming edges finds consumers in minimum-hop order. Marking at enqueue time prevents cycles and repeated work.
