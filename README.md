<img src="docs/mark.svg" width="80" alt="CodeAtlas">

# CodeAtlas

[![CI](https://github.com/TahaKlai/CodeAtlas/actions/workflows/ci.yml/badge.svg)](https://github.com/TahaKlai/CodeAtlas/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-2024-7654df)
![Tree-sitter](https://img.shields.io/badge/Tree--sitter-Java-167e79)

Explore Java architecture from the terminal. CodeAtlas reads a local source tree, links type references to their declarations and traces potential change impact back to individual lines. No JDK or project build is required.

## Try the checkout example

Install stable Rust with Cargo and a native C compiler (MSVC C++ tools on Windows).

```sh
git clone https://github.com/TahaKlai/CodeAtlas.git
cd CodeAtlas
cargo install --path . --locked
codeatlas analyze examples/java-project
codeatlas impact examples/java-project --from shop.store.OrderStore
```

Or replace `codeatlas` with `cargo run --` from this checkout.

```mermaid
flowchart LR
  C[CheckoutController] -->|field and constructor| S[CheckoutService]
  S -->|field and constructor| R[OrderStore]
  R -->|parameter| O[Order]
  S -->|return| O
  C -->|return| O
  A[Receipt] -->|field| B[Refund]
  B -->|field| A
  classDef cycle fill:#45254d,color:#fff,stroke:#dd90ff
  class A,B cycle
```

Selected edges from the [synthetic shop](examples/java-project/shop). Change OrderStore and the reverse search reaches [CheckoutService](examples/java-project/shop/core/CheckoutService.java#L6) in one hop and [CheckoutController](examples/java-project/shop/api/CheckoutController.java#L7) in two. Try adding `--depth 1` to see only direct dependents. This describes potential impact, not guaranteed breakage.

## CLI

| Command followed by a directory | Terminal output |
|---|---|
| scan | Files, declarations and member locations |
| graph | Typed evidence, resolution status and cyclic groups |
| analyze | Both views |
| metrics | Counts of files, types, classes, methods, distinct dependencies and cyclic groups |
| impact --from PACKAGE.Type | Reverse shortest paths with evidence |
| export | Full schema 1 JSON on stdout |

```sh
codeatlas scan examples/java-project --include 'shop/core/**'
codeatlas graph examples/java-project --from shop.api.CheckoutController --depth 2
codeatlas metrics examples/java-project --threads 2
codeatlas export examples/java-project --format json
```

Use repeatable root-relative `--include` and `--exclude` globs, `--max-bytes` (default 2 MiB per file), or `--sequential`. All commands run the analysis pipeline. JSON returns the full report. Keep redirected reports outside public repositories. Inspect only authorized, stable checkouts. Java names and paths can be sensitive.

## What the results mean

The fixture has 5 files, 9 declared types, 4 methods, 10 distinct directed dependencies and one cyclic group. Tarjan finds mutually reachable types in O(V + E). Breadth-first search gives minimum dependency distance in O(V + E). See [architecture and schema](ARCHITECTURE.md) for ownership, complexity and resolution rules.

Syntax matching can miss dynamic calls, nested scopes and library types. Imports alone do not imply class usage. Module aggregation, semantic call resolution, advanced metrics and a dashboard remain on the [roadmap](ROADMAP.md).

On one Windows host, the 5,000-file synthetic scan took a median 890 ms with Rayon versus 2,697 ms sequentially. [Measurements and variability](BENCHMARKS.md).

## Development

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo bench
```

[Project status](PROJECT_STATUS.md) · Built by [Taha Klai](https://github.com/TahaKlai)
