import { useEffect, useState } from "react";
import type { Data, Report } from "./model";
const defaults = {
  Complexity: 10,
  Parameters: 5,
  Nesting: 4,
  "Method length": 60,
  "Type length": 400,
  "Fan-out": 10,
};
const advice = [
  "Split independent decisions into named helpers.",
  "Group related inputs into a value object.",
  "Consider guard clauses.",
  "Extract a smaller operation.",
  "Separate unrelated responsibilities.",
  "Review collaborators and narrow interfaces.",
];
const fmt = (v: number | null) => (v === null ? "—" : v.toFixed(2));
export function Quality({
  r,
  data,
  configure,
  focus,
}: {
  r: Report;
  data: Data;
  configure: boolean;
  focus: (id: number) => void;
}) {
  const [limits, set] = useState<typeof defaults>(
    () =>
      JSON.parse(sessionStorage.getItem("atlas-limits") ?? "null") ?? defaults,
  );
  const [cycle, C] = useState(
      sessionStorage.getItem("atlas-cycle") !== "false",
    ),
    [boundary, B] = useState(
      sessionStorage.getItem("atlas-boundary") !== "false",
    );
  useEffect(() => {
    sessionStorage.setItem("atlas-limits", JSON.stringify(limits));
    sessionStorage.setItem("atlas-cycle", String(cycle));
    sessionStorage.setItem("atlas-boundary", String(boundary));
  }, [limits, cycle, boundary]);
  const { nodes, links } = data;
  const s = r.summary;
  const findings: {
    id: string;
    what: string;
    where: string;
    tip: string;
    i: number;
  }[] = [];
  for (const t of nodes) {
    const add = (id: string, what: string, at: number, tip: string) =>
      findings.push({ id, what, where: t.path + ":" + at, tip, i: t.i });
    function check(
      k: keyof typeof defaults,
      value: number,
      line: number,
      member = "",
    ) {
      if (value > limits[k])
        add(
          k,
          t.name + member + " · " + value + " > " + limits[k],
          line,
          advice[Object.keys(defaults).indexOf(k)],
        );
    }
    const site = t.declaration.at;
    check("Type length", site.end_line - site.line + 1, site.line);
    check("Fan-out", r.graph.dependencies[t.i].length, site.line);
    for (const m of t.members) {
      if (!["method", "constructor"].includes(m.kind)) continue;
      const member = "." + m.name;
      check("Complexity", m.complexity ?? 0, m.at.line, member);
      check("Parameters", m.parameters.length, m.at.line, member);
      check("Nesting", m.nesting, m.at.line, member);
      check("Method length", m.at.end_line - m.at.line + 1, m.at.line, member);
    }
  }
  for (const l of links) {
    const a = nodes[l.a],
      b = nodes[l.b],
      e = l.rows[0];
    const add = (id: string, tip: string) =>
      findings.push({
        i: a.i,
        id,
        what: a.name + " → " + b.name + " · " + e.status,
        where: e.path + ":" + e.evidence.at.line,
        tip,
      });
    if (cycle && l.cycle)
      add(
        "Cycle " + (a.cycle + 1),
        "This edge participates in a cycle. Consider extracting a shared contract.",
      );
    if (boundary && a.role === "Controller" && b.role === "Repository")
      add(
        "Layer boundary",
        "Route data access through the application service.",
      );
  }
  return (
    <section>
      {configure ? (
        <>
          <h2>Review thresholds</h2>
          <p>
            Changes apply to this browser tab. Values strictly above each limit
            produce a warning.
          </p>
          {(Object.keys(defaults) as (keyof typeof defaults)[]).map((k) => (
            <label className="rule" key={k}>
              {k}
              <input
                type="number"
                min={0}
                value={limits[k]}
                onChange={(e) =>
                  set({ ...limits, [k]: Math.max(0, +e.target.value) })
                }
              />
            </label>
          ))}
          <label className="rule">
            Flag type cycles
            <input type="checkbox" checked={cycle} onChange={() => C(!cycle)} />
          </label>
          <label className="rule">
            Flag controller → repository references
            <input
              type="checkbox"
              checked={boundary}
              onChange={() => B(!boundary)}
            />
          </label>
        </>
      ) : (
        <>
          <div className="stats">
            {[
              ["Physical lines", s.physical],
              ["Source lines", s.source],
              ["Comment lines", s.comments],
              [
                "Comment density",
                s.density == null ? "—" : (100 * s.density).toFixed(1) + "%",
              ],
              ["Packages", Object.keys(s.packages).length],
            ].map(([k, v]) => (
              <div key={k}>
                {k}
                <strong>{v}</strong>
              </div>
            ))}
          </div>
        </>
      )}
      <h3>Review warnings · {findings.length}</h3>
      {findings.length === 0 && <p>No matches under these rules.</p>}
      {findings.slice(0, 200).map((f, j) => (
        <button key={j} className="row" onClick={() => focus(f.i)}>
          <span className="warn">{f.id}</span>
          {f.what}
          <small>{f.where}</small>
          <span style={{ width: "100%" }}>{f.tip}</span>
        </button>
      ))}
      {findings.length > 200 && <p>Showing the first 200 warnings.</p>}
      <h3>Package dependencies</h3>
      <p>
        Ca and Ce count distinct incoming and outgoing packages. I = Ce / (Ca +
        Ce). A = abstract types / types. D = |A + I − 1|. A dash indicates no
        coupling.
      </p>
      <table>
        <thead>
          <tr>
            {["Package", "Depends on", "Ca", "Ce", "I", "A", "D"].map((k) => (
              <th key={k}>{k}</th>
            ))}
          </tr>
        </thead>
        <tbody>
          {Object.entries(s.packages).map(([k, p]) => (
            <tr key={k}>
              <td>{k || "Default"}</td>
              <td>{p.outgoing.map((x) => x || "Default").join(", ") || "—"}</td>
              <td>{p.incoming.length}</td>
              <td>{p.outgoing.length}</td>
              <td>{fmt(p.instability)}</td>
              <td>{fmt(p.abstractness)}</td>
              <td>{fmt(p.distance)}</td>
            </tr>
          ))}
        </tbody>
      </table>
      {s.cycles.map((c, i) => (
        <p key={i}>Package cycle group · {c.join(", ")}</p>
      ))}
      <h3>Type metrics</h3>
      {nodes.slice(0, 200).map((n) => (
        <button className="row" key={n.i} onClick={() => focus(n.i)}>
          {n.name}
          <small>
            WMC{" "}
            {n.members.some((m) => m.complexity != null)
              ? n.members.reduce((v, m) => v + (m.complexity ?? 0), 0)
              : "—"}{" "}
            · {r.graph.dependents[n.i].length} in ·{" "}
            {r.graph.dependencies[n.i].length} out
          </small>
        </button>
      ))}
    </section>
  );
}
