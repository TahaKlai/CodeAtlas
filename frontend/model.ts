export type Member = {
  kind: string;
  name: string;
  at: { line: number; end_line: number };
  annotations: string[];
  visibility: string;
  parameters: string[];
  type_name: string | null;
  is_static: boolean;
  is_abstract: boolean;
  complexity: number | null;
  nesting: number;
};
export type Endpoint = {
  method: string;
  path: string | null;
  at: { line: number };
  client: boolean;
  candidates: string[];
};
export type Type = {
  endpoints: Endpoint[];
  id: string;
  declaration: Member;
  members: Member[];
};
export type Edge = {
  from: string;
  target: string;
  path: string;
  status: string;
  evidence: Pick<Member, "kind" | "at" | "name">;
};
export type Report = {
  files: { path: string; package: string; types: Type[] }[];
  graph: {
    nodes: string[];
    dependencies: number[][];
    dependents: number[][];
    edges: Edge[];
    duplicates: string[];
  };
  cycles: number[][];
  ms: number;
  reused: number;
  summary: {
    physical: number;
    source: number;
    comments: number;
    density: number | null;
    cycles: string[][];
    packages: Record<
      string,
      {
        outgoing: string[];
        incoming: string[];
        types: number;
        instability: number | null;
        abstractness: number;
        distance: number | null;
      }
    >;
  };
  warnings: string[];
};
export function walk(adj: number[][], root: number, max = Infinity) {
  const seen = new Map<number, { depth: number; via: number }>([
    [root, { depth: 0, via: root }],
  ]);
  for (const [v, { depth }] of seen)
    if (depth < max)
      for (const w of adj[v] ?? [])
        if (!seen.has(w)) seen.set(w, { depth: depth + 1, via: v });
  return seen;
}
export function model(r: Report) {
  const g = r.graph;
  const types = new Map(
    r.files.flatMap((f) =>
      f.types.map(
        (t) => [t.id, { ...t, path: f.path, pkg: f.package }] as const,
      ),
    ),
  );
  const nodes = g.nodes.map((id, i) => {
    const t = types.get(id)!;
    const role =
      ["Controller", "Service", "Repository", "Entity", "Component"].find(
        (k) =>
          t.declaration.annotations.some((a) => a.endsWith(k)) ||
          t.declaration.name.endsWith(k),
      ) ?? (t.declaration.kind === "interface" ? "Interface" : "Type");
    return {
      ...t,
      i,
      name: t.declaration.name,
      role,
      cycle: r.cycles.findIndex((c) => c.includes(i)),
    };
  });
  const ids = new Map(g.nodes.map((n, i) => [n, i]));
  const evidence = new Map<string, Edge[]>();
  for (const e of g.edges)
    if (["resolved", "inferred"].includes(e.status)) {
      const k = ids.get(e.from) + "-" + ids.get(e.target);
      if (!evidence.has(k)) evidence.set(k, []);
      evidence.get(k)!.push(e);
    }
  const links = g.dependencies.flatMap((targets, a) =>
    targets.map((b) => ({
      a,
      b,
      rows: evidence.get(a + "-" + b)!,
      cycle: nodes[a].cycle >= 0 && nodes[a].cycle === nodes[b].cycle,
    })),
  );
  return { nodes, links };
}
export type Data = ReturnType<typeof model>;
export type NodeInfo = Data["nodes"][number];
export async function api(path: string, post = false) {
  const res = await fetch("/api/" + path, {
    method: post ? "POST" : "GET",
    headers: { "X-CodeAtlas": "local" },
  });
  if (!res.ok)
    throw Error(
      res.status === 409
        ? "Selection or scan cancelled"
        : res.status === 429
          ? "An analysis is already running"
          : "Cannot open this project. Check the directory and try again.",
    );
  return res.status === 204 || path === "cancel" ? null : res.json();
}
export function download(
  text: string,
  name: string,
  mime = "application/json",
) {
  const a = document.createElement("a");
  a.href = URL.createObjectURL(new Blob([text], { type: mime }));
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 5000);
}
export function signature(m: Member) {
  return (
    m.visibility +
    " " +
    m.name +
    (["field", "constant", "formal_parameter"].includes(m.kind)
      ? ""
      : "(" + m.parameters.join(", ") + ")") +
    (m.type_name ? " : " + m.type_name : "")
  );
}
// An edge deletion can split a strongly connected component. Recalculate
// with iterative Kosaraju so deep projects do not exhaust the browser stack.
export function simulate(data: Data, removed: string) {
  const links = data.links.filter((l) => l.a + "-" + l.b !== removed);
  const out = data.nodes.map(() => [] as number[]),
    back = data.nodes.map(() => [] as number[]);
  for (const { a, b } of links) {
    out[a].push(b);
    back[b].push(a);
  }
  const visited = new Set<number>(),
    order: number[] = [];
  for (const { i } of data.nodes) {
    const stack = [i];
    while (stack.length) {
      const v = stack.pop()!;
      if (v < 0) {
        order.push(~v);
        continue;
      }
      if (visited.has(v)) continue;
      visited.add(v);
      stack.push(~v);
      for (const w of out[v]) if (!visited.has(w)) stack.push(w);
    }
  }
  const cycles: number[][] = [];
  const labels = out.map(() => -1);
  while (order.length) {
    const root = order.pop()!;
    if (!visited.delete(root)) continue;
    const part = [root];
    for (const v of part)
      for (const w of back[v]) if (visited.delete(w)) part.push(w);
    if (part.length > 1) {
      for (const i of part) labels[i] = cycles.length;
      cycles.push(part);
    }
  }
  return {
    nodes: data.nodes.map((n) => ({ ...n, cycle: labels[n.i] })),
    links: links.map((l) => ({
      ...l,
      cycle: labels[l.a] >= 0 && labels[l.a] === labels[l.b],
    })),
    cycles,
  };
}
