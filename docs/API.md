# Loopback API

Start CodeAtlas from the project or bundle root. The default base URL is http://127.0.0.1:50900. Use the exact numeric host and port. A supplied Origin must match. Requests other than health require the header `X-CodeAtlas: local`. Responses disable caching. The header prevents ordinary cross-origin web requests and does not authenticate local processes.

| Request | Result |
|---|---|
| GET /api/health | Application name and PID. |
| GET /api/projects | Project labels in index order and native picker availability. |
| POST /api/select | Windows folder dialog. Returns an approved numeric project ID. |
| POST /api/analyze/{id} | Parsed units, raw reference evidence, graph, cycles, package and line summary, reused count, elapsed milliseconds and warnings. |
| GET /api/progress | Current total and processed file counts or null. Discovery can have zero known files. |
| POST /api/cancel | Request cooperative cancellation of the current operation. |
| POST /api/history/{id}/list | Up to 50 first-parent commit IDs and Unix timestamps. |
| POST /api/history/{id}/{sha} | Summary for one listed commit with types, dependencies, file blob IDs, Java complexity, partial count and cycle count. |

Example from PowerShell

```powershell
$headers = @{'X-CodeAtlas'='local'}
$base = 'http://127.0.0.1:50900/api'
Invoke-RestMethod "$base/projects" -Headers $headers
$r = Invoke-RestMethod "$base/analyze/0" -Method Post -Headers $headers
$r.graph.nodes
```

Only one scan, dialog or history operation is admitted at a time. Concurrent work returns 429. Other cases include 403 for origin or header validation, 404 for unknown project ID, 409 for cancelled selection or scan, and 422 for unavailable scans or unsupported snapshots. The picker returns 501 outside Windows. Use the startup flag `--approve` on Linux.

The browser computes view filters, review findings, impact and simulations from the graph. It exports reports locally. Browser cycle groups contain node indexes. The CLI JSON cycle groups contain names. Indexes are only stable within one report.
