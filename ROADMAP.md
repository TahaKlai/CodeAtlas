# Roadmap

The [v0.1.0 release](https://github.com/TahaKlai/CodeAtlas/releases/tag/v0.1.0) covers the browser MVP and selected capabilities from each later milestone. See [status](PROJECT_STATUS.md) and [current limitations](docs/ANALYSIS_LIMITATIONS.md).

| Area | Available | Next verification target |
|---|---|---|
| Explorer | Native Windows folder selection, graph layout, inspector, search, filters, zoom, drag, full screen | Large-project package-first navigation, minimap, keyboard and contrast audit |
| Analysis | Java and TypeScript adapters, source evidence, package metrics, complexity and warnings | Scope-aware generics, call resolution, cohesion, inheritance and token-verified duplication |
| Impact | Reverse BFS, depth limit, simulated pair removal, updated SCCs | Multi-selection, confidence and direction filters, virtual moves and additions |
| Diagrams and reports | Signature preview, JSON, HTML, CSV, print, SVG, PNG and Mermaid | Full UML relationship notation, paginated print layout and report diagrams |
| Full stack | Relative TypeScript named imports and inferred Angular/Spring paths under a shared root | Multiple independent roots, route prefixes, alias and framework fixture suites |
| Evolution | Bounded first-parent snapshot comparison | File churn, module timelines and cancellation during all stages |
| Research | Parallel scan, incremental refresh and reverse traversal timings | Independent labeling for precision, recall and F1, peak memory and rendering studies |
| Distribution | Tested x64 Windows and Linux archives | Signing, reproducible packaging and additional platform verification |

Expand language coverage only after validating richer Java and TypeScript semantics. Keep analysis local and read-only throughout.
