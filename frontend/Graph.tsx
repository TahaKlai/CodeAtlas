import { signature } from "./model";
import { useState, useRef, useMemo } from "react";
import { graphlib, layout } from "@dagrejs/dagre";
import {
  Database,
  Box,
  Globe,
  Layers,
  Braces,
  Diamond,
  Plus,
  Minus,
  Scan,
  Maximize,
  Minimize,
  AlertTriangle,
} from "lucide-react";
import type { Data, NodeInfo } from "./model";
export const roles: Record<string, [string, typeof Box]> = {
  Controller: ["#56bcff", Globe],
  Service: ["#ae8aff", Layers],
  Repository: ["#3dd8b0", Database],
  Entity: ["#ffb561", Box],
  Interface: ["#ef91cf", Diamond],
  Type: ["#92acff", Braces],
  Component: ["#ff87ad", Braces],
};
export function Badge({ n }: { n: NodeInfo }) {
  const [color, Icon] = roles[n.role];
  return (
    <span className="badge" style={{ color, background: color + "18" }}>
      <Icon size={18} />
    </span>
  );
}
type Point = { x: number; y: number };
export function Graph({
  nodes,
  links,
  current,
  pick,
  uml,
  impact,
}: {
  current: number;
  pick: (i: number) => void;
  uml: boolean;
  impact?: ReturnType<typeof import("./model").walk>;
} & Data) {
  const [zoom, Z] = useState(innerWidth < 600 ? 1.85 : 1),
    [pan, P] = useState({ x: 0, y: 0 }),
    [moves, M] = useState<Partial<Record<number, Point>>>({}),
    [full, F] = useState(false);
  const drag = useRef<{ i: number; x: number; y: number; pos: Point } | null>(
    null,
  );
  const w = uml ? 236 : 206;
  const height = (n: NodeInfo) =>
    uml ? 70 + 20 * Math.min(8, n.members.length) : 68;
  const design = useMemo(() => {
    const pos: Record<number, Point> = {};
    const routes: Record<string, Point[]> = {};
    const ranks = ["Controller", "Service", "Repository", "Entity"];
    const layered =
      !uml && nodes.every((n) => ranks.includes(n.role)) && nodes.length <= 20;
    if (layered) {
      const groups = ranks
        .map((r) => nodes.filter((n) => n.role === r))
        .filter((a) => a.length);
      const width = Math.max(...groups.map((a) => a.length)) * 260;
      groups.forEach((group, y) =>
        group.forEach(
          (n, x) =>
            (pos[n.i] = {
              x: width / 2 + (x - (group.length - 1) / 2) * 260,
              y: 55 + y * 146,
            }),
        ),
      );
      return { routes, pos, width, height: 110 + (groups.length - 1) * 146 };
    }
    const g = new graphlib.Graph()
      .setGraph({
        rankdir: "TB",
        nodesep: 38,
        ranksep: 72,
        marginx: 30,
        marginy: 30,
      })
      .setDefaultEdgeLabel(() => ({}));
    nodes.forEach((n) =>
      g.setNode(String(n.i), { width: w, height: height(n) }),
    );
    links.forEach((l) => g.setEdge(String(l.a), String(l.b)));
    layout(g);
    links.forEach(
      (l) =>
        (routes[l.a + "-" + l.b] = g.edge(String(l.a), String(l.b)).points),
    );
    nodes.forEach((n) => (pos[n.i] = g.node(String(n.i))));
    return { routes, pos, width: g.graph().width!, height: g.graph().height! };
  }, [nodes, links, uml]);
  const pts = { ...design.pos, ...moves } as Record<number, Point>;
  const svg = useRef<SVGSVGElement>(null);
  function start(e: React.PointerEvent, i: number) {
    e.stopPropagation();
    svg.current!.setPointerCapture(e.pointerId);
    drag.current = { i, x: e.clientX, y: e.clientY, pos: i < 0 ? pan : pts[i] };
    if (i >= 0) pick(i);
  }
  const fit = () => {
    Z(1);
    P({ x: 0, y: 0 });
    M({});
  };
  const scale = (f: number) => Z((z) => Math.min(4, Math.max(0.3, z * f)));
  const byId = new Map(nodes.map((n) => [n.i, n]));
  return (
    <div
      className={"surface " + (full ? "full" : "")}
      onWheel={(e) => scale(e.deltaY > 0 ? 0.92 : 1.08)}
    >
      <svg
        className="map"
        ref={svg}
        viewBox={[
          -pan.x + (design.width * (1 - 1 / zoom)) / 2,
          -pan.y + (design.height * (1 - 1 / zoom)) / 2,
          design.width / zoom,
          design.height / zoom,
        ].join(" ")}
        onPointerDown={(e) => start(e, -1)}
        onLostPointerCapture={() => (drag.current = null)}
        onPointerMove={(e) => {
          let d = drag.current;
          if (!d) return;
          let k = svg.current!.getScreenCTM()!.a;
          let p = {
            x: d.pos.x + (e.clientX - d.x) / k,
            y: d.pos.y + (e.clientY - d.y) / k,
          };
          if (d.i < 0) P(p);
          else M((m) => ({ ...m, [d.i]: p }));
        }}
      >
        <defs>
          {["#79869e", "#a588ff", "#ff777d", "#43d9b0"].map((c, i) => (
            <marker
              key={i}
              id={"tri" + i}
              markerWidth="8"
              markerHeight="8"
              refX="7"
              refY="4"
              orient="auto"
              markerUnits="userSpaceOnUse"
            >
              <path fill={c} d="M0 0 L8 4 0 8Z" />
            </marker>
          ))}
        </defs>
        {links.map(({ a, b, cycle, rows }) => {
          const s = pts[a],
            t = pts[b],
            dy = t.y - s.y,
            dx = t.x - s.x,
            sign = Math.sign(dx),
            vert = Math.abs(dy) > 60,
            up = Math.sign(dy);
          const y1 =
              s.y +
              (vert ? (up * height(byId.get(a)!)) / 2 : cycle ? -8 * sign : 0),
            y2 =
              t.y -
              (vert ? (up * height(byId.get(b)!)) / 2 : cycle ? 8 * sign : 0);
          const x1 = s.x + (vert ? 0 : (sign * w) / 2),
            x2 = t.x - (vert ? 0 : (sign * w) / 2);
          const c = cycle
            ? 2
            : impact?.has(a) && impact.has(b)
              ? 3
              : a === current || b === current
                ? 1
                : 0;
          const color = ["#79869e", "#a588ff", "#ff777d", "#43d9b0"][c];
          const mid = (y1 + y2) / 2;
          const route = !moves[a] && !moves[b] && design.routes[a + "-" + b];
          return (
            <g key={a + "-" + b}>
              <title>
                {rows
                  .map(
                    (r) =>
                      r.status +
                      " " +
                      r.evidence.kind +
                      " · " +
                      r.path +
                      ":" +
                      r.evidence.at.line,
                  )
                  .join("\n")}
              </title>
              <path
                d={
                  route
                    ? "M" + route.map((p) => p.x + " " + p.y).join(" L")
                    : vert
                      ? "M" +
                        x1 +
                        " " +
                        y1 +
                        " C" +
                        x1 +
                        " " +
                        mid +
                        " " +
                        x2 +
                        " " +
                        mid +
                        " " +
                        x2 +
                        " " +
                        y2
                      : "M" + x1 + " " + y1 + " L" + x2 + " " + y2
                }
                fill="none"
                stroke={color}
                strokeWidth={c ? 2 : 1.45}
                strokeDasharray={
                  rows.every((e) => e.status === "inferred") ? "4 5" : undefined
                }
                markerEnd={"url(#tri" + c + ")"}
              />
              <circle
                cx={route ? route[0].x : x1}
                cy={route ? route[0].y : y1}
                r="3"
                fill={color}
              />
            </g>
          );
        })}
        {nodes.map((n) => {
          const { x, y } = pts[n.i],
            h = height(n),
            [color, Icon] = roles[n.role],
            active = n.i === current;
          return (
            <g
              className="node"
              role="button"
              aria-label={n.id}
              tabIndex={0}
              key={n.i}
              transform={"translate(" + (x - w / 2) + " " + (y - h / 2) + ")"}
              onPointerDown={(e) => start(e, n.i)}
              onKeyDown={(e) => {
                if (e.key === "Enter") pick(n.i);
              }}
            >
              <title>{n.id}</title>
              {active && (
                <rect
                  x="-4"
                  y="-4"
                  width={w + 8}
                  height={h + 8}
                  rx="14"
                  fill="#9571ff30"
                />
              )}
              <rect
                className="tile"
                width={w}
                height={h}
                rx="10"
                fill={active ? "var(--selected)" : "var(--tile)"}
                stroke={active ? "#a485ff" : "var(--border)"}
                strokeWidth={active ? 2 : 1.3}
              />
              <rect
                x="12"
                y="16"
                rx="8"
                width="35"
                height="35"
                fill={color + "1c"}
              />
              <Icon x={19} y={23} size={21} color={color} />
              <text
                x="57"
                y="29"
                fontWeight="620"
                fontSize={n.name.length > 17 ? 12.3 : 14}
                fill="var(--text)"
              >
                {n.name.length > 20 ? n.name.slice(0, 18) + "…" : n.name}
              </text>
              <text x="57" y="48" fontSize="12" fill="var(--muted)">
                {impact?.get(n.i)?.depth
                  ? impact.get(n.i)!.depth + " hop(s)"
                  : uml
                    ? n.declaration.kind
                    : n.role}
              </text>
              {n.cycle >= 0 && (
                <AlertTriangle x={w - 24} y="38" size={14} color="#ff8484" />
              )}
              {uml &&
                n.members.slice(0, 8).map((m, j) => (
                  <text
                    key={j}
                    x="14"
                    y={76 + j * 20}
                    fontFamily="monospace"
                    fontSize="13"
                    fill="var(--text)"
                  >
                    <title>{signature(m)}</title>
                    <tspan
                      textDecoration={m.is_static ? "underline" : undefined}
                      fontStyle={m.is_abstract ? "italic" : undefined}
                    >
                      {signature(m).length > 26
                        ? signature(m).slice(0, 25) + "…"
                        : signature(m)}
                    </tspan>
                  </text>
                ))}
            </g>
          );
        })}
      </svg>
      <div className="zoom">
        {[
          [Minus, () => scale(0.85), "Zoom out"],
          [null, null, Math.round(zoom * 100) + "%"],
          [Plus, () => scale(1.18), "Zoom in"],
          [Scan, fit, "Fit graph"],
          [full ? Minimize : Maximize, () => F(!full), "Fullscreen"],
        ].map(([I, fn, label]: any) =>
          I ? (
            <button key={label} title={label} onClick={fn}>
              <I size={16} />
            </button>
          ) : (
            <small key={label}>{label}</small>
          ),
        )}
      </div>
    </div>
  );
}
