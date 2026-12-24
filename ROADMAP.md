# Roadmap

1. **Java extraction** — shipped initial CLI. Next add signature-level annotation spans, record components and scope tests.
2. **Dependency analysis** — shipped type graph and traversals. Next add Java module descriptors, package aggregation, scoped generics and conservative call resolution with fixtures.
3. **Quality** — define and test LOC, complexity, coupling, inheritance, cohesion and duplication before enabling configurable findings.
4. **Impact** — extend type BFS to file and module selection, snapshot comparison and simulated edge removal.
5. **Languages** — extract adapters for TypeScript, JavaScript, Rust, Python and Go. Test Spring and Angular evidence separately.
6. **Visualization** — localhost Axum/Tokio API, SQLite snapshots and React/TypeScript graph explorer. Add accessible navigation, class diagrams, impact highlighting and browser tests.
7. **Rules and history** — evidence-backed CI policies and read-only Git snapshots without checkout or hooks.
8. **Research** — extend the baseline with incremental invalidation, memory tracking, realistic ground truth and independent replication.

Before a stable release, review private-path handling, freeze the CLI schema, test installation from packaged binaries on Linux and Windows, verify checksums and document supported inputs.
