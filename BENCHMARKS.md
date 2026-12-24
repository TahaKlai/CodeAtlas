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
