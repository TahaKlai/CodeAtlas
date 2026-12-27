# Architecture

```mermaid
flowchart LR
  Root[Authorized directory] --> Walk[Ignore-aware discovery]
  Walk --> Workers[Rayon or sequential reader]
  Workers --> Java[Tree-sitter Java and TypeScript]
  Java --> IR[Owned units and sites]
  IR --> Index[Type index]
  Index --> Graph[Forward and reverse adjacency]
  Graph --> SCC[Tarjan]
  Graph --> BFS[Impact and paths]
  IR --> Report[Serde JSON or terminal]
  SCC --> Report
  BFS --> Report
  Report --> Axum[Axum loopback API]
  Axum --> UI[React and SVG]
  UI --> Sim[In-memory simulation]
```

## Boundaries and ownership

The CLI in src/main.rs owns the report lifetime. The library in src/lib.rs sorts file paths before distributing work. Indexed Rayon collection preserves this order. Each worker owns a UTF-8 buffer, parser and tree. Java nodes borrow that tree. src/java.rs copies just the declaration data and spans into Unit so the source and tree can drop before graph construction. src/graph.rs borrows the resulting units. Its evidence references cannot outlive them.

An AST groups tokens into constructs such as a field declaration and its type. The adapter walks declarations, including nested member types. It retains annotation names, package and import sites, field names, method and constructor names, and type references. A site starts at one-based line and UTF-8 byte column and ends at an exclusive position. Multiple fields in a declaration share its site.

## Reading schema 1

The selected directory defines one analysis scope. Files carry package names. A graph node is a fully qualified declared type. Integers index graph.nodes in this report only. Duplicate IDs get flagged and excluded from resolution. Import declarations belong to files and are retained even if unused. Counting them as type usage would create false edges in multi-class files.

For each supported reference the resolver checks explicit imports, qualified names, same-package names and finally wildcard candidates. Resolved means a syntax match to an indexed type. Inferred means one indexed wildcard candidate. Ambiguous means conflicting candidates or duplicate definitions. External marks recognized missing platform names. Other gaps stay unresolved, including implicit String. There is no classpath, scope-complete binding or bytecode inspection. Method type parameters, inner scopes and shadowing can produce false matches. Syntax errors allow partial extraction. Review warnings before relying on any result.

graph.edges retains each evidence site. Only resolved and inferred pairs between distinct types enter adjacency. A field and a constructor can yield two evidence rows for one dependency. Class self-use is excluded from cycle detection. dependency_first_sccs orders the condensation DAG with dependencies before consumers. A cyclic group is a set, not an ordered cycle path.

## Algorithms

Let V denote unique types, E distinct internal pairs, R reference sites, I maximum imports per file and D maximum out-degree. Ignoring identifier lengths, ordered indexing and candidate lookup cost roughly O((V + R(I + 1)) log(V + I + 2) + R log(D + 2)). Graph storage including evidence is O(V + E + R). File discovery also sorts F paths in O(F log F).

* Iterative Tarjan pushes a vertex once, tracks its discovery index and lowest reachable active index, and pops an SCC when these agree. Completed components cannot lower an active index. Emission gives the dependency-first order.
* Iterative DFS over both directions finds weak components. BFS over outgoing edges finds dependencies. Reversing the adjacency answers who depends on the selected type. First discovery fixes minimum hop count. Follow via to recover a shortest chain. Multiple equally short explanations can exist.
* Each traversal takes O(V + E) time and O(V) working space. Terminal impact evidence currently rescans R rows per reached vertex. JSON materialization also copies the report in memory.

## Safety model

Use a stable local checkout you are authorized to inspect. Discovery stays under the selected directory, disables parent ignore discovery, honors in-tree .gitignore rules, filters hidden paths and common outputs, skips linked entries and checks canonical containment. Names containing secret, password, credential or privatekey are skipped. The scanner accepts .java and .ts, excluding .d.ts and .generated.ts. The reader consumes at most the configured byte limit plus one sentinel byte. ASTs deeper than 128 are skipped after parsing. These are defensive filters, not a sandbox against concurrent filesystem substitution or secret detection inside arbitrary Java. Reports contain names and paths. Keep them private. Working-tree analysis invokes no build tools or repository code. Git Evolution separately reads committed trees via libgit2. The local Axum service is optional for CLI analysis.

## Browser and history boundaries

The Axum binary serves frontend/dist. Tokio dispatches a single admitted scan or history operation to blocking workers. Rayon parallelizes eligible files. A native Windows dialog registers directories with server-local numeric IDs. See [the API contract](docs/API.md).

The Tree-sitter TypeScript adapter uses the common Unit representation. It assigns each file a ts: module ID and recognizes simple relative named imports. HTTP linking runs after both adapters finish. One candidate produces an inferred edge. Multiple matching declarations stay in endpoint evidence. Named roles are display heuristics.

Only pre-link units enter the in-memory cache. A matching relative path and BLAKE3 digest permits reuse. Every scan repeats discovery, byte limits, hashing, linking and graph analysis. The cache replaces its previous set on each scan with a 32 MiB input budget charging at least 1 KiB per file. This budget does not cap total process memory.

The React client lays out layered views and uses Dagre for general graphs. Browser impact walks the reverse adjacency supplied by Rust. Simulation drops a pair on a copy and recomputes components with iterative Kosaraju. Neither report data nor files are patched.

History requests read first-parent commit IDs and tree blobs without a checkout. A separate snapshot summary is returned for each selection. No file data is served by an arbitrary path route.
