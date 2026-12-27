import { useState, useRef } from "react";
import { download, type Report } from "./model";
import { Download, FileDown } from "lucide-react";

function cell(v: string | number) {
  const s = String(v);
  return (
    '"' + (/^[\s]*[=+@-]/.test(s) ? "'" : "") + s.replaceAll('"', '""') + '"'
  );
}
function csv(r: Report) {
  const rows = [
    ["From", "Target", "Kind", "Status", "File", "Line"],
    ...r.graph.edges.map((e) => [
      e.from,
      e.target,
      e.evidence.kind,
      e.status,
      e.path,
      e.evidence.at.line,
    ]),
  ];
  download(
    rows.map((row) => row.map(cell).join(",")).join("\r\n"),
    "references.csv",
    "text/csv;charset=utf-8",
  );
}
export function Reports({
  r,
  name,
  stamp,
}: {
  r: Report;
  name: string;
  stamp: string;
}) {
  const [sections, set] = useState(["Package metrics", "Cycles", "References"]);
  const content = useRef<HTMLDivElement>(null);
  const names = r.graph.nodes;
  function save() {
    const html =
      '<!doctype html><html lang="en"><meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="default-src \'none\';style-src \'unsafe-inline\'"><title>CodeAtlas architecture report</title><style>body{font:15px/1.6 system-ui;max-width:1000px;margin:5% auto;padding:0 3%;color:#161b2a}h2,h3{color:#5b38ae}table{width:100%;border-collapse:collapse;text-align:left}td,th{padding:7px;border-bottom:1px solid #ddd;overflow-wrap:anywhere}tr{break-inside:avoid}</style><body>' +
      content.current!.innerHTML +
      "</body></html>";
    download(html, "architecture.html", "text/html;charset=utf-8");
  }
  return (
    <section>
      <div className="reportTools">
        {["Package metrics", "Cycles", "References"].map((s) => (
          <label key={s}>
            <input
              type="checkbox"
              checked={sections.includes(s)}
              onChange={() =>
                set(
                  sections.includes(s)
                    ? sections.filter((x) => x !== s)
                    : [...sections, s],
                )
              }
            />
            {s}
          </label>
        ))}
        <button onClick={() => csv(r)}>
          <Download />
          Evidence CSV
        </button>
        <button onClick={save}>
          <Download />
          Save HTML
        </button>
        <button className="solid" onClick={() => print()}>
          <FileDown />
          Print / Save PDF
        </button>
      </div>
      <div ref={content}>
        <h2>CodeAtlas · {name}</h2>
        <p>
          Analyzed {stamp} · {r.files.length} files · {names.length} types ·{" "}
          {r.graph.dependencies.reduce((v, l) => v + l.length, 0)} internal
          dependencies · {r.cycles.length} cycle groups
        </p>
        <p>
          {r.summary.source} source lines in {r.summary.physical} physical
          lines. Scope includes eligible Java and TypeScript files up to 2 MiB.
          Syntax matches may omit runtime dependencies. Inferred references
          require review.
        </p>
        {r.warnings.map((w, i) => (
          <p key={i}>{w}</p>
        ))}
        {r.graph.duplicates.map((id) => (
          <p key={id}>Duplicate type · {id}</p>
        ))}
        {sections.includes("Package metrics") && (
          <>
            <h3>Package metrics</h3>
            <table>
              <thead>
                <tr>
                  <th>Package or module</th>
                  <th>Types</th>
                  <th>Fan-in</th>
                  <th>Fan-out</th>
                  <th>Instability</th>
                </tr>
              </thead>
              <tbody>
                {Object.entries(r.summary.packages).map(([k, v]) => (
                  <tr key={k}>
                    <td>{k || "Default"}</td>
                    <td>{v.types}</td>
                    <td>{v.incoming.length}</td>
                    <td>{v.outgoing.length}</td>
                    <td>{v.instability?.toFixed(2) ?? "—"}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </>
        )}
        {sections.includes("Cycles") && (
          <>
            <h3>Cycles</h3>
            {r.cycles.length ? (
              r.cycles.map((c, i) => (
                <p key={i}>{c.map((j) => names[j]).join(", ")}</p>
              ))
            ) : (
              <p>No cyclic groups detected.</p>
            )}
          </>
        )}
        {sections.includes("References") && (
          <>
            <h3>References</h3>
            <table>
              <thead>
                <tr>
                  {["From", "Target", "Kind", "Status", "Evidence"].map((x) => (
                    <th key={x}>{x}</th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {r.graph.edges.slice(0, 1000).map((e, i) => (
                  <tr key={i}>
                    <td>{e.from}</td>
                    <td>{e.target}</td>
                    <td>{e.evidence.kind}</td>
                    <td>{e.status}</td>
                    <td>
                      {e.path}:{e.evidence.at.line}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
            {r.graph.edges.length > 1000 && (
              <p>
                First 1,000 references shown. Use the CSV for all references.
              </p>
            )}
          </>
        )}
      </div>
    </section>
  );
}
