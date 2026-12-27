# CodeAtlas interview practice

## A · From analysis to an interactive graph

**Why copy declaration names out of the syntax tree?** Tree-sitter nodes borrow a tree and their text points into the source buffer. Owned names and spans let both drop before graph construction. The graph then borrows stable units for evidence.

**Why use a blocking worker with Tokio?** Parsing consumes CPU and performs synchronous file reads. A blocking task keeps the event loop available for progress and cancellation. One admitted job bounds simultaneous project scans while Rayon distributes its files.

**Why can two references result in one dependency?** A field and a constructor parameter can reference the same type. The evidence list preserves both occurrences. Deduplicated adjacency gives one directed pair for graph algorithms.

## B · Java and quality

**Can a package cycle exist without a type cycle?** Yes. A.x may reference B.y and B.z may reference A.w. The packages form a cycle even if the four types never lead back to their starting vertex.

**What does instability measure?** With one incoming package and three outgoing packages, Ce / (Ca + Ce) is 0.75. The number describes dependency direction. It alone says nothing about how often code changes.

**Why document a complexity convention?** Different tools count boolean operators, cases and lambdas differently. Explicit counting rules and small hand-calculated examples make comparisons reproducible.

## C · Impact and simulation

**Why reverse BFS?** If consumers reference providers, the incoming adjacency lists identify consumers. BFS discovers minimum-hop paths. Enqueue-time marking prevents repeated work inside cycles.

**Why recalculate components after removing one edge?** Removing one pair can split a strongly connected component into many independent groups. A previous label may become invalid. Recomputing takes linear graph time.

**Can a potential dependent remain unaffected?** Yes. A public interface might remain compatible. Reachability prioritizes review and tests. It cannot establish runtime breakage.

## D · Cross-language evidence

**Why use language adapters?** Java packages and TypeScript file modules have different naming rules. Each parser produces declarations and references with the same span structure so the graph engine can be shared.

**Why is the Dispatch match inferred?** The syntax supplies a verb and compatible path. A runtime proxy or base URL could still redirect the request.

**How do ambiguous routes behave?** Candidate server declarations remain in the report. Multiple candidates produce no inferred edge, avoiding invented certainty in impact analysis.

## E · History and research

**Why is caching the final graph unsafe?** An unchanged client may lose a match when a server endpoint changes. Cache pre-link declarations and rerun resolution for the entire project.

**Why was refresh slower on small inputs?** It still reads and hashes files, clones units and rebuilds indexes. The 100-file experiment measured higher median time. Additional profiling would be needed to attribute the difference to a particular cost.

**How do you compare revisions without disturbing work in progress?** Open the object database, enumerate first-parent commits, and read tree blobs into the analyzer. Compare qualified names and pairs, since numeric node indexes can change.

## F · Shipping

**What does a package smoke test catch?** It exercises the extracted archive from a fresh path, catching missing assets, executables, path quoting and launcher assumptions that source-tree tests can miss.

**What does a checksum prove?** It verifies that a downloaded file matches the published digest. Independent publisher authentication requires a trusted signature or equivalent provenance.

**What is the next validation study?** Construct a blind, manually labeled corpus containing positive, negative and ambiguous examples. Measure precision and recall separately by language, reference kind and confidence level.
