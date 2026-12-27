<img src="frontend/public/mark.svg" width="80" alt="CodeAtlas">

# CodeAtlas

[![CI](https://github.com/TahaKlai/CodeAtlas/actions/workflows/ci.yml/badge.svg)](https://github.com/TahaKlai/CodeAtlas/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-2024-7654df)
![Tree-sitter](https://img.shields.io/badge/Tree--sitter-Java%20%2B%20TypeScript-167e79)
![React](https://img.shields.io/badge/React-19-4281a4)

Explore a Java or TypeScript project in your browser. Select a class to see who depends on it, inspect the evidence down to the line, and try removing an edge without touching the repository. The Rust engine runs on your computer. It does not build the project or contact its endpoints.

![CodeAtlas exploring the Orbit service cycle](docs/screens/explorer.png)

## Launch the browser app

**Windows** · Extract a [release bundle](https://github.com/TahaKlai/CodeAtlas/releases) and double-click **CodeAtlas.cmd**. The same launcher works in a source checkout with the development prerequisites below. It opens [127.0.0.1:50900](http://127.0.0.1:50900). Use **Stop CodeAtlas.cmd** to shut down this instance.

**Linux** · In the extracted bundle run `./bin/codeatlas serve examples/Orbit --approve /path/to/project` and open the loopback URL. See [installation](docs/INSTALL.md).

**Build from source** · Install stable Rust, a C/C++ compiler, Node 22.12+ with npm, Git and CMake for native dependencies. Windows users can run `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/start.ps1`. Stop the instance before passing `-Rebuild` after pulling changes. For a manual build on either platform run these commands from the repo root.

```sh
npm ci --prefix frontend
npm run build --prefix frontend
cargo run --locked -- serve examples/Orbit
```

### Three investigations to try

1. Open **Orbit**. Select OrderService and expand its PaymentService evidence. In **Simulator** remove the OrderService → PaymentService edge. The original single cycle group disappears. Navigate away to discard the simulation.
2. Open **Workspace → java-project** and search for OrderStore. **Change Impact** shows CheckoutService one hop away and CheckoutController two hops away.
3. Open **Workspace → Dispatch → API Mapping**. The TypeScript request at [tracking.service.ts line 9](examples/Dispatch/client/tracking.service.ts#L9) matches a [Spring route](examples/Dispatch/server/ParcelController.java#L14) by method and path. The next call uses a variable and stays dynamic.

| Inspect class members | Follow reverse dependencies |
|---|---|
| ![UML view](docs/screens/uml.png) | ![Impact view](docs/screens/impact.png) |

[API mapping screenshot](docs/screens/mapping.png) · [Metrics](docs/METRICS.md) · [Local API](docs/API.md) · [Interview guide](docs/INTERVIEW_GUIDE.md)

### Using your own repository

On Windows select **Workspace → Open local folder**. Approve only a stable directory you control. Choose a common parent for related frontend and backend sources. Select the repository root for **Git Evolution**. Private names and routes can occur in exports. Keep them outside public Git. The app does not send telemetry or load remote fonts.

Filter the explorer by role or package, drag nodes, zoom, fit or switch to full screen. Graph exports use the visible subgraph. **Reports** offers HTML, CSV and print-to-PDF. **Export JSON** includes the original analysis. **Architecture Rules** keeps thresholds in this browser tab. **Refresh** rereads eligible files and reuses unchanged declarations.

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

Syntax matching can miss dynamic calls, nested scopes and library types. Imports alone do not imply class usage. The explorer displays up to 60 types at once. Review [analysis limitations](docs/ANALYSIS_LIMITATIONS.md) and the [roadmap](ROADMAP.md).

On one Windows host, the 5,000-file synthetic scan took a median 890 ms with Rayon versus 2,697 ms sequentially. [Measurements and variability](BENCHMARKS.md).

## Development

Run the Chrome integration suite with installed Chrome and the debug executable built by Cargo. It uses temporary synthetic repositories on port 50907.

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo bench
npm --prefix frontend run lint
npm --prefix frontend run build
npm --prefix frontend test
```

[Project status](PROJECT_STATUS.md) · Built by [Taha Klai](https://github.com/TahaKlai)
