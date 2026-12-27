import { Reports } from "./Reports";
import { History } from "./History";
import { Mapping } from "./Mapping";
import { diagram } from "./export";
import { Quality } from "./Quality";
import { createRoot } from "react-dom/client";
import { useEffect, useState, useMemo, useRef } from "react";
import {
  HistoryIcon,
  Cable,
  Gauge,
  Scale,
  Search,
  PanelLeft,
  FolderOpen,
  LayoutDashboard,
  Network,
  GitFork,
  Boxes,
  Radio,
  FileDown,
  ChevronDown,
  Sun,
  Moon,
  RefreshCw,
  Download,
  ArrowUpRight,
  ArrowDownLeft,
  ChevronRight,
  FileCode2,
  TriangleAlert,
  X,
  Plus,
  ShieldCheck,
  SlidersHorizontal,
  Check,
  Layers,
  Activity,
  ListFilter,
  ArrowRight,
  Settings2,
  FlaskConical,
} from "lucide-react";
import { simulate, model, api, walk, download, type Report } from "./model";
import { Graph, Badge, roles } from "./Graph";
import "@fontsource-variable/inter/index.css";
import "./style.css";
const pages = [
  "Workspace",
  "Project Overview",
  "Architecture Explorer",
  "Dependencies",
  "UML Diagrams",
  "Change Impact",
  "Reports",
  "Settings",
  "Simulator",
  "Research",
  "Code Quality",
  "Architecture Rules",
  "API Mapping",
  "Git Evolution",
];
const icons = [
  FolderOpen,
  LayoutDashboard,
  Network,
  GitFork,
  Boxes,
  Radio,
  FileDown,
  Settings2,
  SlidersHorizontal,
  FlaskConical,
  Gauge,
  Scale,
  Cable,
  HistoryIcon,
];
function App() {
  const [report, R] = useState<Report>(),
    [project, J] = useState(0),
    [roots, A] = useState<{ projects: string[]; picker: boolean }>({
      projects: [],
      picker: false,
    });
  const [page, G] = useState(2),
    [selected, S] = useState(0),
    [open, O] = useState(true),
    [query, Q] = useState(""),
    [mini, B] = useState(innerWidth < 1000),
    [light, L] = useState(localStorage.theme === "light");
  const [busy, H] = useState("Starting engine"),
    [error, E] = useState(""),
    [stamp, T] = useState(""),
    [filter, V] = useState("All types"),
    [depth, D] = useState(5),
    [removed, U] = useState(""),
    [wide, W] = useState(290);
  const search = useRef<HTMLInputElement>(null);
  function go(p: number) {
    U("");
    G(p);
    V("All types");
    Q("");
    if (innerWidth < 800) B(true);
  }
  async function load(i: number) {
    E("");
    H("Scanning source files");
    const timer = setInterval(async () => {
      const p = await api("progress").catch(() => null);
      if (p?.total) H((s) => s && p.processed + " / " + p.total + " files");
    }, 350);
    try {
      const r: Report = await api("analyze/" + i, true);
      R(r);
      J(i);
      T(new Date().toLocaleString());
      S(
        r.graph.dependencies.reduce(
          (best, x, j, a) => (x.length > a[best].length ? j : best),
          0,
        ),
      );
      O(innerWidth >= 900);
      go(2);
      U("");
    } catch (e) {
      E(String(e));
    } finally {
      clearInterval(timer);
      H("");
    }
  }
  async function choose() {
    H("Choose a folder in Windows");
    E("");
    try {
      const i = await api("select", true);
      A(await api("projects"));
      await load(i);
    } catch (e) {
      E(String(e));
      H("");
    }
  }
  useEffect(() => {
    api("projects")
      .then((a) => {
        A(a);
        load(0);
      })
      .catch((e) => {
        E(String(e));
        H("");
      });
    function key(e: KeyboardEvent) {
      if ((e.ctrlKey || e.metaKey) && e.key === "k") {
        e.preventDefault();
        search.current?.focus();
      }
      if (e.key === "Escape") Q("");
    }
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  }, []);
  const data = useMemo(() => report && model(report), [report]);
  const nodes = data?.nodes ?? [],
    links = data?.links ?? [],
    n = nodes[selected],
    g = report?.graph;
  function pick(i: number) {
    U("");
    S(i);
    O(true);
    Q("");
  }
  function focus(i: number) {
    go(2);
    pick(i);
  }
  const impact = useMemo(
    () => walk(g?.dependents ?? [], selected, depth),
    [g, selected, depth],
  );
  const reduced = useMemo(
    () =>
      walk(
        g?.dependents.map((a, b) => a.filter((i) => i + "-" + b !== removed)) ??
          [],
        selected,
        depth,
      ),
    [g, selected, removed, depth],
  );
  const simulated = useMemo(
    () => (page === 8 && data && removed ? simulate(data, removed) : null),
    [page, data, removed],
  );
  const visible = useMemo(() => {
    let list = (simulated?.nodes ?? nodes).filter(
      (x) =>
        filter === "All types" ||
        (filter === "Cycles"
          ? x.cycle >= 0
          : x.role === filter || filter === "pkg:" + x.pkg),
    );
    if (page === 5 || page === 8)
      list = list.filter(
        (x) => impact.has(x.i) || g?.dependencies[selected]?.includes(x.i),
      );
    if (list.length > 60)
      list = [
        ...list.filter((x) => x.i === selected),
        ...list.filter((x) => x.i !== selected),
      ].slice(0, 60);
    const ids = new Set(list.map((x) => x.i));
    return {
      nodes: list,
      links: (simulated?.links ?? links).filter(
        (l) =>
          ids.has(l.a) &&
          ids.has(l.b) &&
          (page !== 8 || removed !== l.a + "-" + l.b),
      ),
    };
  }, [data, filter, page, impact, selected, removed]);
  const exportJson = () =>
    download(JSON.stringify(report, null, 2), "codeatlas.json");
  const toggle = () => {
    localStorage.theme = light ? "dark" : "light";
    L(!light);
  };
  const name = roots.projects[project] ?? "Project";
  const matches = nodes
    .filter((t) => t.id.toLowerCase().includes(query.toLowerCase()))
    .slice(0, 10);
  const stats = [
    ["Source files", report?.files.length],
    ["Source lines", report?.summary.source],
    ["Classes", nodes.filter((t) => t.declaration.kind === "class").length],
    [
      "Interfaces",
      nodes.filter((t) => t.declaration.kind === "interface").length,
    ],
    ["Types", nodes.length],
    [
      "Methods",
      nodes.reduce(
        (s, t) => s + t.members.filter((m) => m.kind === "method").length,
        0,
      ),
    ],
    ["Dependencies", links.length],
    ["Cycle groups", report?.cycles.length],
  ];
  const isImpact = page === 5 || page === 8;
  const view = [2, 4, 5, 8].includes(page);
  return (
    <div className={"app " + (mini ? "mini " : "") + (light ? "light" : "")}>
      <header>
        <div className="brand">
          <img width="31" src="/mark.svg" />
          CodeAtlas
        </div>
        <button title="Toggle sidebar" onClick={() => B(!mini)}>
          <PanelLeft />
        </button>
        <button className="project" onClick={() => go(0)}>
          <FolderOpen />
          {name}
          <ChevronDown size={14} />
        </button>
        <div className="search">
          <Search />
          <input
            ref={search}
            placeholder="Search components..."
            value={query}
            onChange={(e) => Q(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter" && matches.length) focus(matches[0].i);
            }}
          />
          <kbd>Ctrl K</kbd>
          {query && (
            <div className="results">
              {matches.map((t) => (
                <button key={t.id} onClick={() => focus(t.i)}>
                  <Badge n={t} />
                  {t.id}
                </button>
              ))}
              {!matches.length && "No matching types"}
            </div>
          )}
        </div>
        <span className="status" title={"Last analyzed " + stamp}>
          <i /> {busy || (report ? "Analysis ready" : "Offline")}
        </span>
        <button
          title="Refresh analysis"
          disabled={!!busy}
          onClick={() => load(project)}
        >
          <RefreshCw />
        </button>
        <button title="Switch theme" onClick={toggle}>
          {light ? <Moon /> : <Sun />}
        </button>
      </header>
      <nav>
        {[0, 1, 2, 3, 4, 5, 8, 10, 11, 12, 13, 9, 6, 7].map((i) => {
          const Icon = icons[i];
          return (
            <div key={i} className={"nav" + i}>
              {[0, 2, 9].includes(i) && (
                <label>
                  {i === 0 ? "Project" : i === 2 ? "Explore" : "Tools"}
                </label>
              )}
              <button
                title={pages[i]}
                className={page === i ? "active" : ""}
                onClick={() => go(i)}
              >
                <Icon />
                <span>{pages[i]}</span>
              </button>
            </div>
          );
        })}
        <div className="privacy">
          <ShieldCheck />
          <span>Local only</span>
        </div>
      </nav>
      <main>
        <div className="heading">
          <div>
            <h1>{pages[page]}</h1>
            <div className="sub">
              {report ? (
                <>
                  <span>{nodes.length} types</span> ·{" "}
                  <span>{links.length} dependencies</span> ·{" "}
                  <button
                    className="warn"
                    onClick={() => {
                      go(2);
                      V("Cycles");
                      if (report.cycles.length) pick(report.cycles[0][0]);
                    }}
                  >
                    <TriangleAlert size={14} />
                    {report.cycles.length} cycle group
                    {report.cycles.length === 1 ? "" : "s"}
                  </button>
                </>
              ) : (
                name
              )}
            </div>
          </div>
          {report && (
            <button className="solid" onClick={exportJson}>
              <Download /> Export JSON
            </button>
          )}
        </div>
        {error && (
          <div className="error">
            {error}
            <button onClick={() => E("")}>
              <X />
            </button>
          </div>
        )}
        {busy ? (
          <section>
            {busy}{" "}
            {busy.startsWith("Choose") ? null : (
              <button onClick={() => api("cancel", true)}>Cancel</button>
            )}
          </section>
        ) : page === 0 ? (
          <section>
            <h2>Open a Java or TypeScript project</h2>
            <p>
              Choose an authorized directory. Analysis stays on this computer.
              Approved folders remain available until the server stops.
            </p>
            {roots.picker && (
              <button className="solid" onClick={choose}>
                <Plus /> Open local folder
              </button>
            )}
            <h3>Available projects</h3>
            {roots.projects.map((p, i) => (
              <button className="row" key={i} onClick={() => load(i)}>
                <FolderOpen />
                {p}
                <small>{i < 3 ? "Bundled example" : "Approved folder"}</small>
                {project === i && <Check />}
                <ChevronRight />
              </button>
            ))}
          </section>
        ) : page === 7 ? (
          <section>
            <h2>Appearance</h2>
            <button className="row" onClick={toggle}>
              Theme <small>{light ? "Light" : "Dark"}</small>
            </button>
            <h3>Analysis</h3>
            <p>Java + TypeScript · Tree-sitter · Rayon · 2 MiB per file</p>
            <p>
              Session-only project selection. Exports may include private
              identifiers and paths.
            </p>
          </section>
        ) : page === 13 ? (
          <History project={project} />
        ) : page === 9 ? (
          <section>
            <h2>Incremental refresh</h2>
            <p>
              One Java file changed per round. Median of five runs, milliseconds
              except impact traversal in microseconds.
            </p>
            <table>
              <thead>
                <tr>
                  {[
                    "Files",
                    "Full",
                    "Refresh",
                    "Speedup",
                    "Graph",
                    "Impact (μs)",
                  ].map((s) => (
                    <th key={s}>{s}</th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {[
                  [
                    100, 16.941, 20.387, 15.667, 23.663, 15.714, 22.999, 0.303,
                    8,
                  ],
                  [
                    500, 66.702, 59.569, 56.914, 69.559, 52.444, 65.215, 1.001,
                    21,
                  ],
                  [
                    1000, 124.824, 116.111, 115.458, 153.983, 113.66, 117.295,
                    2.096, 81,
                  ],
                  [
                    5000, 593.946, 569.704, 570.797, 1026.082, 548.165, 741.328,
                    12.844, 264,
                  ],
                ].map(([n, full, inc, , , , , g, t]) => (
                  <tr key={n}>
                    <td>{n}</td>
                    <td>{full}</td>
                    <td>{inc}</td>
                    <td>{(full / inc).toFixed(2)}×</td>
                    <td>{g}</td>
                    <td>{t}</td>
                  </tr>
                ))}
              </tbody>
            </table>
            <p>
              Checking content and copying cached declarations outweighed
              parsing savings for 100 tiny files. The two experiments used
              different analyzer versions.
            </p>
            <h2>Parallel parsing</h2>
            <p>
              Baseline study · Windows · Ryzen 5 5600H · 12 workers · five
              measured scans per mode. Median milliseconds for synthetic Java
              chains.
            </p>
            {[
              [100, 55.553, 17.08],
              [500, 250.601, 76.168],
              [1000, 405.817, 126.61],
              [5000, 2697.296, 889.887],
            ].map(([size, a, b]) => (
              <div key={size}>
                <h3>
                  {size} files · {(a / b).toFixed(2)}×
                </h3>
                <div className="bar" style={{ width: a / 27 + "%" }} />
                Sequential {a} ms
                <div className="bar green" style={{ width: b / 27 + "%" }} />
                Rayon {b} ms
              </div>
            ))}
          </section>
        ) : !report || !n || !g ? (
          <section>
            <h2>No Java or TypeScript types found</h2>
            <button onClick={() => go(0)}>Choose another project</button>
            {report?.warnings.map((w, i) => (
              <p key={i}>{w}</p>
            ))}
          </section>
        ) : page === 6 ? (
          <Reports r={report} name={name} stamp={stamp} />
        ) : page === 1 ? (
          <section>
            <h2>
              {name} ·{" "}
              {[
                ...new Set(
                  report.files.map((f) =>
                    f.path.endsWith(".ts") ? "TypeScript" : "Java",
                  ),
                ),
              ].join(" + ")}
            </h2>
            <p>
              Analyzed at {stamp} in {report.ms.toFixed(2)} ms · {report.reused}{" "}
              unchanged files reused
            </p>
            <div className="stats">
              {stats.map(([k, v]) => (
                <div key={k}>
                  {k}
                  <strong>{v}</strong>
                </div>
              ))}
            </div>

            <h3>Most connected types</h3>
            {[...nodes]
              .sort(
                (a, b) =>
                  g.dependencies[b.i].length +
                  g.dependents[b.i].length -
                  g.dependencies[a.i].length -
                  g.dependents[a.i].length,
              )
              .slice(0, 8)
              .map((t) => (
                <button className="row" key={t.i} onClick={() => focus(t.i)}>
                  <Badge n={t} />
                  {t.name}
                  <small>
                    {g.dependents[t.i].length} in · {g.dependencies[t.i].length}{" "}
                    out
                  </small>
                </button>
              ))}
            <h3>Packages</h3>
            {[...new Set(nodes.map((t) => t.pkg))].map((pkg) => (
              <button
                className="row"
                key={pkg}
                onClick={() => {
                  go(2);
                  V("pkg:" + pkg);
                  pick(nodes.find((x) => x.pkg === pkg)!.i);
                }}
              >
                {pkg || "Default"} · {nodes.filter((t) => t.pkg === pkg).length}{" "}
                types
              </button>
            ))}
            <h3>Diagnostics</h3>
            {[...report.warnings, ...g.duplicates].map((w, i) => (
              <p key={i}>{w}</p>
            ))}
            {report.cycles.map((c, i) => (
              <p key={i}>
                Cycle group · {c.map((j) => nodes[j].name).join(", ")}
              </p>
            ))}
          </section>
        ) : (page === 10 || page === 11) && data ? (
          <Quality
            key={project}
            r={report}
            data={data}
            configure={page === 11}
            focus={focus}
          />
        ) : page === 12 && data ? (
          <Mapping data={data} focus={focus} />
        ) : page === 3 ? (
          <section>
            <h2>Reference evidence</h2>
            {g.edges.map((e, i) => (
              <button
                className="row"
                key={i}
                onClick={() => focus(g.nodes.indexOf(e.from))}
              >
                {e.from} → {e.target}
                <small>
                  {e.status} · {e.evidence.kind} · {e.path}:{e.evidence.at.line}
                </small>
              </button>
            ))}
          </section>
        ) : (
          view && (
            <div className="workspace">
              <article>
                <div className="toolbar">
                  <ListFilter />
                  <select
                    aria-label="Filter types"
                    value={filter}
                    onChange={(e) => {
                      V(e.target.value);
                      const t = nodes.find((x) =>
                        e.target.value === "Cycles"
                          ? x.cycle >= 0
                          : x.role === e.target.value ||
                            e.target.value === "pkg:" + x.pkg,
                      );
                      if (t) pick(t.i);
                    }}
                  >
                    {[
                      "All types",
                      "Cycles",
                      ...new Set(nodes.map((t) => t.role)),
                    ].map((v) => (
                      <option key={v}>{v}</option>
                    ))}
                    <optgroup label="Packages and modules">
                      {Object.keys(report.summary.packages).map((pkg) => (
                        <option key={pkg} value={"pkg:" + pkg}>
                          {pkg || "Default package"}
                        </option>
                      ))}
                    </optgroup>
                  </select>
                  {isImpact ? (
                    <>
                      <label>Depth</label>
                      <input
                        aria-label="Depth"
                        type="number"
                        min="1"
                        max="100"
                        value={depth}
                        onChange={(e) => {
                          U("");
                          D(Math.min(100, Math.max(1, +e.target.value)));
                        }}
                      />
                    </>
                  ) : (
                    <>
                      <span className="divider" />
                      <button
                        className={filter === "Cycles" ? "on" : ""}
                        onClick={() => {
                          V(filter === "Cycles" ? "All types" : "Cycles");
                          if (report.cycles.length) pick(report.cycles[0][0]);
                        }}
                      >
                        <Activity />
                        Cycles
                      </button>
                    </>
                  )}
                  <span className="grow" />
                  {visible.nodes.length > 0 && (
                    <select
                      className="diagram"
                      aria-label="Export diagram"
                      value=""
                      onChange={(e) =>
                        diagram(e.target.value, visible).catch(() =>
                          E("Diagram export failed"),
                        )
                      }
                    >
                      <option value="" disabled>
                        Export
                      </option>
                      <option>SVG</option>
                      <option>PNG</option>
                      <option>Mermaid</option>
                    </select>
                  )}
                  <small>
                    {visible.nodes.length} of {nodes.length} types
                  </small>
                  <button
                    title="Toggle inspector"
                    className={open ? "on" : ""}
                    onClick={() => O(!open)}
                  >
                    <PanelLeft style={{ transform: "rotate(180deg)" }} />
                  </button>
                </div>
                {visible.nodes.length ? (
                  <Graph
                    {...visible}
                    key={project + ":" + page + filter}
                    current={selected}
                    pick={pick}
                    uml={page === 4}
                    impact={isImpact ? reduced : undefined}
                  />
                ) : (
                  <p>No matching types</p>
                )}
                <footer>
                  {visible.links.some((l) =>
                    l.rows.every((r) => r.status === "inferred"),
                  ) && <span>┄ Inferred</span>}
                  {[...new Set(nodes.map((t) => t.role))].map((r) => (
                    <span key={r}>
                      <i style={{ background: roles[r][0] }} />
                      {r}
                    </span>
                  ))}
                  <span>
                    <i className="cycle" />
                    Cycle
                  </span>
                </footer>
              </article>
              {open && (
                <aside style={{ width: wide }}>
                  <div
                    className="handle"
                    onPointerDown={(e) =>
                      e.currentTarget.setPointerCapture(e.pointerId)
                    }
                    onPointerMove={(e) => {
                      if (e.currentTarget.hasPointerCapture(e.pointerId))
                        W(
                          Math.max(
                            250,
                            Math.min(440, innerWidth - e.clientX - 24),
                          ),
                        );
                    }}
                  />
                  <div className="asidehead">
                    <Layers />
                    Type inspector
                    <button title="Close inspector" onClick={() => O(false)}>
                      <X />
                    </button>
                  </div>
                  <div className="details">
                    <div className="title">
                      <Badge n={n} />
                      <div>
                        <h2>{n.name}</h2>
                        <small>{n.pkg || "Default package"}</small>
                      </div>
                    </div>
                    <div className="file">
                      <FileCode2 />
                      {n.path}:{n.declaration.at.line}
                    </div>
                    {n.declaration.annotations.map((a, i) => (
                      <code key={i}>@{a} </code>
                    ))}
                    {!isImpact ? (
                      <button className="impact" onClick={() => go(5)}>
                        <Radio />
                        Analyze impact
                        <ArrowRight />
                      </button>
                    ) : (
                      <>
                        <h3>Potential impact</h3>
                        <small>
                          {
                            new Set(
                              [...reduced.keys()]
                                .filter((i) => i !== selected)
                                .map((i) => nodes[i].pkg),
                            ).size
                          }{" "}
                          dependent packages
                        </small>
                        <p>
                          {reduced.size - 1} dependents within {depth} hops
                        </p>
                        {page === 8 && (
                          <>
                            <select
                              aria-label="Remove dependency"
                              value={removed}
                              onChange={(e) => U(e.target.value)}
                            >
                              <option value="">No edge removed</option>
                              {links
                                .filter(
                                  (l) => impact.has(l.b) && impact.has(l.a),
                                )
                                .map((l) => (
                                  <option
                                    key={l.a + "-" + l.b}
                                    value={l.a + "-" + l.b}
                                  >
                                    Remove {nodes[l.a].name} → {nodes[l.b].name}
                                  </option>
                                ))}
                            </select>
                            <p>
                              Dependencies {links.length} →{" "}
                              {simulated?.links.length ?? links.length}
                              <br />
                              Cycle groups {report.cycles.length} →{" "}
                              {simulated?.cycles.length ?? report.cycles.length}
                              <br />
                              Before {impact.size - 1} · After{" "}
                              {reduced.size - 1}
                            </p>
                          </>
                        )}
                        {[...reduced].slice(1).map(([i, s]) => (
                          <div className="chain" key={i}>
                            {s.depth} · {nodes[i].name} → {nodes[s.via].name}
                            <small>
                              {
                                links.find((l) => l.a === i && l.b === s.via)
                                  ?.rows[0].path
                              }
                              :
                              {
                                links.find((l) => l.a === i && l.b === s.via)
                                  ?.rows[0].evidence.at.line
                              }
                            </small>
                          </div>
                        ))}
                      </>
                    )}
                    {page === 8 && <h3>Original references</h3>}
                    {[g.dependencies[selected], g.dependents[selected]].map(
                      (ids, j) => (
                        <div key={j}>
                          <h3>
                            {j ? <ArrowDownLeft /> : <ArrowUpRight />}
                            {j ? "Dependents" : "Dependencies"}{" "}
                            <b>{ids.length}</b>
                          </h3>
                          {ids.map((i) => {
                            const l = links.find(
                              (l) =>
                                l.a === (j ? i : selected) &&
                                l.b === (j ? selected : i),
                            )!;
                            return (
                              <div key={i}>
                                <button
                                  className="rel"
                                  onClick={() => {
                                    V("All types");
                                    pick(i);
                                  }}
                                >
                                  <i
                                    style={{
                                      background: roles[nodes[i].role][0],
                                    }}
                                  />
                                  {nodes[i].name}
                                  <ChevronRight />
                                </button>
                                <details>
                                  <summary>
                                    {l.rows[0].evidence.kind} ·{" "}
                                    {l.rows[0].status}
                                  </summary>
                                  {l.rows.map((r, k) => (
                                    <p key={k}>
                                      {r.evidence.kind} · {r.status} · {r.path}:
                                      {r.evidence.at.line}
                                    </p>
                                  ))}
                                </details>
                              </div>
                            );
                          })}
                        </div>
                      ),
                    )}
                    <h3>
                      Members <b>{n.members.length}</b>
                    </h3>
                    {n.members.map((m, i) => (
                      <p key={i}>
                        {m.kind} · {m.name} L{m.at.line}
                      </p>
                    ))}
                  </div>
                </aside>
              )}
            </div>
          )
        )}
      </main>
    </div>
  );
}
createRoot(document.getElementById("root")!).render(<App />);
