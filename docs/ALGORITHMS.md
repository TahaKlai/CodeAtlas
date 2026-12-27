# Graph algorithms

See [architecture](../ARCHITECTURE.md) for the index and traversal complexity and [metrics](METRICS.md) for counting rules.

A directed pair A → B means A references B. Tarjan emits strongly connected components with dependencies first. Within a component each type can reach every other type. The emission order is not a sequence of edges. Build the package graph by mapping each endpoint to its owner, dropping internal links and deduplicating neighboring packages. An SCC in the package graph may exist even without a type-level SCC.

For impact, traverse incoming edges from the changed type. Mark on enqueue to guarantee one visit and one minimum-distance predecessor per vertex. Follow predecessors to explain each result, then look up the source evidence for every consecutive pair. Depth filters limit the BFS. Complexity is O(V + E) in the worst case.

A simulated removal builds new adjacency arrays. Iterative Kosaraju records finish order on outgoing edges then visits the transpose in reverse finish order. Each new tree is one SCC. Comparing group counts and reverse reachability before and after costs O(V + E) time and O(V + E) additional storage. This avoids mutating Rust's report and remains safe for deep chains.

The Rust test suite compares Tarjan against mutual reachability on all 65,536 directed graphs of four labeled vertices, including self-loops. Browser tests independently remove a supported edge in Orbit and check that the cycle disappears.
