# CodeAtlas handoff

[Public repository](https://github.com/TahaKlai/CodeAtlas) · [v0.1.0](https://github.com/TahaKlai/CodeAtlas/releases/tag/v0.1.0) · [Installation](docs/INSTALL.md)

Release commit f2c6e61. Windows and Ubuntu [CI](https://github.com/TahaKlai/CodeAtlas/actions/runs/52122944179) and [extracted package verification](https://github.com/TahaKlai/CodeAtlas/actions/runs/52122954463) passed. The archives contain the binary, compiled web assets, fixtures, instructions and third-party notices. The GitHub release includes SHA-256 sidecars. Do not replace this tag or its artifacts.

## Resume

Run CodeAtlas.cmd or scripts/start.ps1 from the Windows checkout. Visit http://127.0.0.1:50900. Stop with scripts/stop.ps1 before using scripts/start.ps1 -Rebuild to incorporate source changes. The desktop preview in browser-preview remains a separate fixed fixture viewer.

| Milestone | Commits | Verification |
|---|---|---|
| CLI | 43521d7, 0a620bb, 3007473, 86c4775, 120df06, bc95227 | Original parser, exhaustive four-node SCC tests, deep chain, CLI and measurements |
| Browser | 1520e4f, cf1c335, e0b60f4 | [Chrome and CI](https://github.com/TahaKlai/CodeAtlas/actions/runs/51667138427), Windows picker used on Orbit, second-instance stop verified |
| Quality | a2dbd44, 69147fe | [Metrics and configurable thresholds](https://github.com/TahaKlai/CodeAtlas/actions/runs/51667566294) |
| Simulation | 56a5378, 8d85460 | [Edge removal and exports](https://github.com/TahaKlai/CodeAtlas/actions/runs/51667739577), selectable HTML and CSV verified in release CI |
| Mapping | 43c2441, 4dc347d | [Dispatch route inference, dynamic and ambiguous cases](https://github.com/TahaKlai/CodeAtlas/actions/runs/51668429408) |
| Research and Git | 5a63e7d, bb9e25e | [Cache invalidation and comparison](https://github.com/TahaKlai/CodeAtlas/actions/runs/52122646349), [raw data](docs/refresh.csv) |
| Distribution | f2c6e61 | Both x64 archives tested and published. Chrome suite also passed against the downloaded Windows executable. |

## Local evidence

14 Windows Rust integration tests passed along with rustfmt and Clippy with warnings denied. The Unix-only symlink test is covered on Linux. Frontend checks include Prettier, strict TypeScript, Vite and Chrome through playwright-core. Chrome covered 1440×900, 1280×720, 1920×1080 and 390×844. [Explorer](docs/screens/explorer.png) · [Impact](docs/screens/impact.png) · [UML](docs/screens/uml.png) · [API mapping](docs/screens/mapping.png).

Storage at the start of the browser work was 303,818,229 bytes. After verification and selective build cleanup the workspace measured about 779 MiB including local artifacts. Cargo and npm shared caches are outside this measurement. One locked compiler DLL prevented a complete debug cleanup. The ready executable was preserved. The next cargo build may recompile dependencies.

Use [interview questions](docs/INTERVIEW_GUIDE.md), [measurements](BENCHMARKS.md), [limitations](docs/ANALYSIS_LIMITATIONS.md) and [roadmap](ROADMAP.md). Start future work with package-first graph scaling and broader semantic tests. No private CRM data was used.
