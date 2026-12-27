import { useState, useEffect } from "react";
import { api } from "./model";
type Rev = { id: string; seconds: number };
type Snapshot = {
  types: string[];
  dependencies: [string, string][];
  files: Record<string, string>;
  cycles: number;
  complexity: number;
  partial: number;
};
export function History({ project }: { project: number }) {
  const [revs, set] = useState<Rev[]>([]),
    [a, A] = useState(""),
    [b, B] = useState("");
  const [pair, P] = useState<Snapshot[]>([]),
    [busy, H] = useState(true),
    [error, E] = useState("");
  const base = "history/" + project + "/";
  useEffect(() => {
    let active = true;
    api(base + "list", true)
      .then((list: Rev[]) => {
        if (active) {
          set(list);
          A(list[1]?.id ?? "");
          B(list[0]?.id ?? "");
        }
      })
      .catch(() => {
        if (active)
          E(
            "Open the top-level folder of a local Git project. Bundled examples do not contain their own Git history.",
          );
      })
      .finally(() => {
        if (active) H(false);
      });
    return () => {
      active = false;
    };
  }, [project]);
  async function compare() {
    E("");
    H(true);
    P([]);
    try {
      const first = await api(base + a, true);
      P([first, await api(base + b, true)]);
    } catch {
      E(
        "Comparison cancelled or unavailable. Check snapshot limits and repository history.",
      );
    } finally {
      H(false);
    }
  }
  const [x, y] = pair;
  function difference(before: string[], after: string[]) {
    const s = new Set(before);
    return after.filter((v) => !s.has(v));
  }
  const edges = (s: Snapshot) =>
    s.dependencies.map(([from, to]) => from + " → " + to);
  return (
    <section>
      <h2>Revision comparison</h2>
      <p>
        Last 50 first-parent commits · Java and TypeScript files · No checkout
      </p>
      {error && <p>{error}</p>}
      {busy ? (
        <button onClick={() => api("cancel", true)}>Cancel analysis</button>
      ) : revs.length < 2 ? (
        <p>Two commits are required.</p>
      ) : (
        <>
          {[a, b].map((v, j) => (
            <label className="rule" key={j}>
              {j ? "After" : "Before"}
              <select
                value={v}
                onChange={(e) => {
                  P([]);
                  (j ? B : A)(e.target.value);
                }}
              >
                {revs.map((r) => (
                  <option key={r.id} value={r.id}>
                    {r.id.slice(0, 9)} ·{" "}
                    {new Date(r.seconds * 1000).toLocaleString()}
                  </option>
                ))}
              </select>
            </label>
          ))}
          <button disabled={a === b} className="solid" onClick={compare}>
            Compare revisions
          </button>
          {pair.length > 0 && (
            <>
              <div className="stats">
                {[
                  "Types",
                  "Dependencies",
                  "Cycle groups",
                  "Java complexity",
                ].map((k, i) => (
                  <div key={k}>
                    {k}
                    <strong>
                      {[x, y]
                        .map(
                          (s) =>
                            [
                              s.types.length,
                              s.dependencies.length,
                              s.cycles,
                              s.complexity,
                            ][i],
                        )
                        .join(" → ")}
                    </strong>
                  </div>
                ))}
              </div>
              {x.partial + y.partial > 0 && (
                <p>
                  Partial or skipped files · {x.partial} → {y.partial}
                </p>
              )}
              {[
                [
                  "Changed files",
                  [
                    ...new Set([
                      ...Object.keys(x.files),
                      ...Object.keys(y.files),
                    ]),
                  ].filter((k) => x.files[k] !== y.files[k]),
                ],
                ["Added types", difference(x.types, y.types)],
                ["Removed types", difference(y.types, x.types)],
                ["New dependencies", difference(edges(x), edges(y))],
                ["Removed dependencies", difference(edges(y), edges(x))],
              ].map(([title, items]) => (
                <div key={String(title)}>
                  <h3>
                    {title} · {items.length}
                  </h3>
                  {(items as string[]).slice(0, 100).map((i) => (
                    <p key={i}>{i}</p>
                  ))}
                </div>
              ))}
            </>
          )}
        </>
      )}
    </section>
  );
}
