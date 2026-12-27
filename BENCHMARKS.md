# Java scan baseline

Run `cargo bench --locked` at 120df06. [Raw observations in microseconds](docs/results.csv). Windows x64, AMD Ryzen 5 5600H, 12 logical processors, 19.9 GiB visible RAM, Rust 1.100.1, bench optimization level 2, 12 Rayon workers.

The harness writes a temporary chain of tiny Java classes. Each Node after the first has a field of the preceding type. Each size receives one warm-up per mode and five timed runs per mode with alternating order. Scan includes discovery, reads, parsing and extraction. It excludes generation, graph work and output. Speedup divides serial median by parallel median. Parentheses show min–max. Graph includes resolution and adjacency construction. Graph and SCC columns report medians following parallel scans, both algorithms run serially.

| Files | Serial ms | Rayon ms | Speedup | Rayon files/s | Graph ms | SCC ms |
|---:|---:|---:|---:|---:|---:|---:|
| 100 | 55.553 (51.852–57.594) | 17.08 (13.975–23.817) | 3.25× | 5855 | 0.225 | 0.024 |
| 500 | 250.601 (211.198–291.286) | 76.168 (69.883–116.994) | 3.29× | 6564 | 1.438 | 0.098 |
| 1000 | 405.817 (389.819–432.346) | 126.61 (117.998–132.889) | 3.21× | 7898 | 1.995 | 0.191 |
| 5000 | 2697.296 (2092.231–3843.768) | 889.887 (674.559–2303.446) | 3.03× | 5619 | 16.074 | 1.068 |

Parallel scans won on median at every size. Throughput dropped after 1,000 files. The slowest parallel 5,000-file scan exceeded the fastest serial scan. These timings cannot isolate scheduler, storage, cache or background load effects.

The harness checks all N−1 evidence rows against the preceding index, their resolved status, counts and SCC count. This tests a simple positive case. It does not estimate general Java precision or recall. Wildcards, aliasing, inheritance and negative examples require separate ground truth. No incremental, peak-memory or isolated parser timings are claimed.

## Incremental refresh experiment

At 5a63e7d run `cargo bench --locked --bench refresh`. [Raw measurements](docs/refresh.csv). Same Windows host and 12-worker configuration as the baseline. Do not compare absolute times across revisions because the newer parser also computes source metrics. Each trial changes one integer literal in Node0.java. After a warm-up pair, five measured pairs alternate which mode runs first. Both modes read every file. Incremental scans additionally hash input and reuse unchanged, unlinked units. The harness checks exactly N−1 hits on warm incremental scans and zero on full scans.

| Files | Full ms (range) | Refresh ms (range) | Full / refresh | Graph ms | Impact μs |
|---:|---:|---:|---:|---:|---:|
| 100 | 16.941 (15.667–23.663) | 20.387 (15.714–22.999) | 0.83× | 0.303 | 8 |
| 500 | 66.702 (56.914–69.559) | 59.569 (52.444–65.215) | 1.12× | 1.001 | 21 |
| 1,000 | 124.824 (115.458–153.983) | 116.111 (113.660–117.295) | 1.08× | 2.096 | 81 |
| 5,000 | 593.946 (570.797–1,026.082) | 569.704 (548.165–741.328) | 1.04× | 12.844 | 264 |

All values are medians. Graph time includes resolution and adjacency construction following incremental scans. Impact time is the reverse BFS from Node0 reaching N−1 nodes. The scan timings exclude both graph operations, data generation, report serialization and browser rendering.

Reuse was slower at 100 files and the advantage was modest at larger sizes. Measurements overlap. File IO, digest computation, cloning and other concurrent work can dominate parsing for these short files. The largest full run exceeded one second. Five repetitions on one host do not establish a general speedup. The ground truth is a generated chain. Memory, browser render performance and real-world precision/recall remain open research questions.
