import type { Data } from "./model";
export function Mapping({
  data,
  focus,
}: {
  data: Data;
  focus: (i: number) => void;
}) {
  const all = data.nodes.flatMap((t) => t.endpoints.map((e) => ({ ...e, t })));
  const clients = all.filter((e) => e.client),
    back = all.filter((e) => !e.client);
  const category = (e: (typeof clients)[number]) =>
    !e.path
      ? "Dynamic"
      : e.candidates.length === 1
        ? "Inferred"
        : e.candidates.length > 1
          ? "Ambiguous"
          : "Unresolved";
  return (
    <section>
      <h2>HTTP references</h2>
      <p>
        Static candidates within this workspace. No requests were sent. Select a
        row to inspect its type.
      </p>
      <div className="stats">
        {[
          ["Server routes", back.length],
          ["Client calls", clients.length],
          ...["Inferred", "Dynamic", "Ambiguous", "Unresolved"].map((k) => [
            k,
            clients.filter((e) => category(e) === k).length,
          ]),
        ].map(([k, v]) => (
          <div key={k}>
            {k}
            <strong>{v}</strong>
          </div>
        ))}
      </div>
      {!all.length && (
        <p>Open Dispatch in Workspace to explore a full-stack example.</p>
      )}
      <h3>Client requests</h3>
      {clients.map((e, i) => (
        <button className="row" key={i} onClick={() => focus(e.t.i)}>
          <code>
            {e.method} {e.path ?? "unknown path"}
          </code>
          <span>{category(e)}</span>
          {e.candidates.join(", ")}
          <small>
            {e.t.path}:{e.at.line}
          </small>
        </button>
      ))}
      <h3>Server declarations</h3>
      {back.map((e, i) => (
        <button className="row" key={i} onClick={() => focus(e.t.i)}>
          <code>
            {e.method} {e.path ?? "unknown path"}
          </code>
          {e.t.name}
          <small>
            {e.t.path}:{e.at.line}
          </small>
        </button>
      ))}
      <p>
        A single compatible verb and path yields an inferred type edge. Multiple
        candidates, missing routes and nonliteral paths stay separate. Template
        parameters are placeholders.
      </p>
    </section>
  );
}
