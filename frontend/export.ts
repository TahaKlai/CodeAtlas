import { download, type Data } from "./model";
export function mermaid(data: Data) {
  const lines = ["classDiagram"];
  for (const n of data.nodes) {
    const alias = "T" + n.i;
    lines.push(
      "class " + alias + '["' + n.id.replace(/[^\p{L}\p{N}._$]/gu, "_") + '"]',
    );
    for (const m of n.members) {
      if (!/^[\p{L}\p{N}_$]+$/u.test(m.name)) continue;
      lines.push(
        alias +
          " : " +
          m.visibility +
          m.name +
          (m.kind === "method" || m.kind === "constructor" ? "()" : ""),
      );
    }
  }
  for (const { a, b, rows } of data.links) {
    const kinds = rows.map((r) => r.evidence.kind);
    const relation = kinds.includes("extends")
      ? "--|>"
      : kinds.includes("implements")
        ? "..|>"
        : kinds.includes("field")
          ? "-->"
          : "..>";
    lines.push(
      "T" +
        a +
        " " +
        relation +
        " T" +
        b +
        " : " +
        (rows.every((e) => e.status === "inferred") ? "inferred " : "") +
        [...new Set(kinds)].join(", "),
    );
  }
  return lines.join("\n");
}
export async function diagram(kind: string, data: Data) {
  if (kind === "Mermaid") {
    download(mermaid(data), "architecture.mmd", "text/plain");
    return;
  }
  const svg = document.querySelector<SVGSVGElement>(".map")!;
  const clone = svg.cloneNode(true) as SVGSVGElement;
  const bounds = svg.getBBox();
  const w = bounds.width + 50,
    h = bounds.height + 50;
  clone.setAttribute("viewBox", [bounds.x - 25, bounds.y - 25, w, h].join(" "));
  clone.setAttribute("width", String(w));
  clone.setAttribute("height", String(h));
  const css = getComputedStyle(svg);
  for (const name of ["--text", "--muted", "--tile", "--selected", "--border"])
    clone.style.setProperty(name, css.getPropertyValue(name));
  clone.style.background = css.getPropertyValue("--bg");
  clone.style.fontFamily = "Arial, sans-serif";
  const text = new XMLSerializer().serializeToString(clone);
  if (kind === "SVG") {
    download(text, "architecture.svg", "image/svg+xml");
    return;
  }
  const image = new Image();
  image.src = URL.createObjectURL(new Blob([text], { type: "image/svg+xml" }));
  try {
    await image.decode();
    const canvas = document.createElement("canvas");
    const scale = Math.min(2, 5000 / w, 5000 / h);
    canvas.width = Math.round(w * scale);
    canvas.height = Math.round(h * scale);
    const ctx = canvas.getContext("2d")!;
    ctx.fillStyle = css.getPropertyValue("--bg");
    ctx.fillRect(0, 0, canvas.width, canvas.height);
    ctx.drawImage(image, 0, 0, canvas.width, canvas.height);
    const a = document.createElement("a");
    a.href = canvas.toDataURL();
    a.download = "architecture.png";
    a.click();
  } finally {
    URL.revokeObjectURL(image.src);
  }
}
