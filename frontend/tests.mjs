import { execFileSync } from "node:child_process";
import { chromium } from "playwright-core";
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { readFile, mkdir, writeFile, rm, mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
const port = 50907,
  url = "http://127.0.0.1:" + port,
  headers = { "X-CodeAtlas": "local" };
const tmp = await mkdtemp(join(tmpdir(), "atlas-e2e-"));
const binary =
  process.platform === "win32"
    ? "target/debug/codeatlas.exe"
    : "./target/debug/codeatlas";
const child = spawn(
  binary,
  ["serve", "examples/Orbit", "--port", String(port), "--approve", tmp],
  { cwd: "..", stdio: "inherit" },
);
let browser;
try {
  let ready = false;
  for (let i = 0; i < 50; i++) {
    try {
      const res = await fetch(url + "/api/health");
      assert.equal((await res.json()).pid, child.pid);
      ready = true;
      break;
    } catch {
      await new Promise((r) => setTimeout(r, 100));
    }
  }
  assert.ok(ready);
  assert.equal((await fetch(url + "/api/projects")).status, 403);
  assert.equal(
    (
      await fetch(url + "/api/projects", {
        headers: { ...headers, origin: "https://example.org" },
      })
    ).status,
    403,
  );
  assert.equal(
    (await fetch(url + "/api/analyze/999", { headers, method: "POST" })).status,
    404,
  );
  browser = await chromium.launch({ channel: "chrome" });
  const p = await browser.newPage({ viewport: { width: 1440, height: 900 } });
  const errors = [];
  p.on("pageerror", (e) => {
    errors.push(e);
    console.error(e);
  });
  p.setDefaultTimeout(5500);
  const click = (title) => p.getByTitle(title, { exact: true }).first().click();
  const snap = async (name) => {
    await p.evaluate(() => document.fonts.ready);
    await p.mouse.move(0, 0);
    await p.waitForTimeout(220);
    await p.screenshot({ path: "../target/screens/" + name + ".png" });
  };
  const count = async (n) => {
    await p
      .locator(".node")
      .nth(n - 1)
      .waitFor();
    assert.equal(await p.locator(".node").count(), n);
  };
  await mkdir("../target/screens", { recursive: true });
  await p.goto(url);
  await count(12);
  await snap("explorer");
  for (const [width, height] of [
    [1280, 720],
    [1920, 1080],
    [390, 844],
  ]) {
    await p.setViewportSize({ width, height });
    if (width === 390) {
      await click("Toggle sidebar");
      await click("Close inspector");
    }
    await snap("view" + width);
    assert.equal(
      await p.evaluate(() => document.body.scrollWidth <= innerWidth),
      true,
    );
  }
  await p.setViewportSize({ width: 1440, height: 900 });
  await click("Toggle sidebar");
  await click("Toggle inspector");
  await click("Zoom in");
  await p.getByText("118%").waitFor();
  const vb = () => p.locator(".map").getAttribute("viewBox");
  await click("Fit graph");
  const prev = await vb();
  await p.mouse.move(268, 240);
  await p.mouse.down();
  await p.mouse.move(335, 275);
  await p.mouse.up();
  await p.waitForTimeout(120);
  assert.notEqual(await vb(), prev);
  await click("Fit graph");
  await p.locator('[aria-label="orbit.service.PaymentService"]').click();
  assert.equal(await p.locator("aside h2").textContent(), "PaymentService");
  await p.locator(".search input").fill("OrderService");
  await p.keyboard.press("Enter");
  assert.equal(await p.locator("aside h2").textContent(), "OrderService");
  await p.getByRole("button", { name: "Cycles", exact: true }).click();
  await count(2);
  await p.getByLabel("Filter types").selectOption("All types");
  await p.getByText("Analyze impact").click();
  await p.getByText("3 dependents within", { exact: false }).waitFor();
  await snap("impact");
  await click("Simulator");
  await p.getByLabel("Remove dependency").selectOption({ index: 1 });
  await p.getByText("Before 3 · After 2").waitFor();
  await p
    .getByLabel("Remove dependency")
    .selectOption({ label: "Remove OrderService → PaymentService" });
  await p.getByText(/Cycle groups 1 → 0/).waitFor();
  await click("Change Impact");
  await p.getByText("3 dependents within", { exact: false }).waitFor();
  await click("UML Diagrams");
  await count(12);
  await snap("uml");
  for (const format of ["SVG", "PNG", "Mermaid"]) {
    const file = p.waitForEvent("download");
    await p.getByLabel("Export diagram").selectOption({ label: format });
    const buf = await readFile(await (await file).path());
    if (format === "PNG") assert.equal(buf.toString("ascii", 1, 4), "PNG");
    else
      assert.ok(
        buf.toString().includes(format === "SVG" ? "<svg" : "classDiagram"),
      );
  }
  await click("Switch theme");
  await click("Project Overview");
  await snap("overview");
  await click("Code Quality");
  await p.getByText("129", { exact: true }).waitFor();
  await p.getByText("Review warnings · 2").waitFor();
  await click("Architecture Rules");
  await p.getByLabel("Flag type cycles").uncheck();
  await p.getByText("Review warnings · 0").waitFor();
  await p.getByLabel("Parameters").fill("2");
  await p.getByText("Review warnings · 1").waitFor();
  await click("Code Quality");
  await p.getByText("Review warnings · 1").waitFor();
  await click("Reports");
  await p.getByText("Print / Save PDF").waitFor();
  for (const [button, needle] of [
    ["Save HTML", "<table>"],
    ["Evidence CSV", '"From","Target"'],
  ]) {
    const pending = p.waitForEvent("download");
    await p.getByText(button).click();
    const result = await readFile(await (await pending).path(), "utf8");
    assert.ok(result.includes(needle) && result.includes("OrderService"));
  }
  await p.getByLabel("References", { exact: true }).uncheck();
  assert.equal(await p.getByText("References", { exact: true }).count(), 1);
  await click("Code Quality");
  await p.getByText("Review warnings · 1").waitFor();
  await click("Reports");
  const file = p.waitForEvent("download");
  await p.getByText("Export JSON").click();
  assert.equal(
    JSON.parse(await readFile(await (await file).path(), "utf8")).graph.nodes
      .length,
    12,
  );
  await click("Workspace");
  await p.getByText("java-project").click();
  await count(9);
  await snap("shop");
  await click("Workspace");
  await p.getByText("Dispatch").click();
  await count(5);
  await click("API Mapping");
  await p.getByText("Dynamic", { exact: true }).waitFor();
  await p.getByText("Inferred", { exact: true }).waitFor();
  await snap("mapping");
  await click("Workspace");
  await p.locator("section .row").last().click();
  await p.getByText("No Java or TypeScript types found").waitFor();
  const src = "class Test { int x; }";
  await writeFile(join(tmp, "Test.java"), src);
  await click("Refresh analysis");
  await count(1);
  assert.equal(await readFile(join(tmp, "Test.java"), "utf8"), src);
  const git = (...args) =>
    execFileSync(
      "git",
      [
        "-c",
        "user.name=Example",
        "-c",
        "user.email=fixture@example.invalid",
        "-c",
        "commit.gpgSign=false",
        "-c",
        "core.hooksPath=.disabled-hooks",
        ...args,
      ],
      { cwd: tmp },
    );
  git("init", "-q", "--template=", "-b", "main");
  git("add", "Test.java");
  git("commit", "-qm", "initial");
  await writeFile(join(tmp, "Test.java"), "class Test { B b; } class B {}");
  git("add", "Test.java");
  git("commit", "-qm", "add B");
  await click("Git Evolution");
  await p.getByText("Compare revisions").click();
  await p.getByText("Test → B").waitFor();
  await click("Research");
  await p.getByText("Incremental refresh").waitFor();
  await click("Architecture Explorer");
  await p.route("**/api/analyze/*", async (route) => {
    await new Promise((r) => setTimeout(r, 500));
    await route.fulfill({ status: 422 });
  });
  await click("Refresh analysis");
  await p.getByText("Scanning source files", { exact: true }).waitFor();
  await p.locator(".error").waitFor();
  assert.deepEqual(errors, []);
  console.log(
    "PASS: API restrictions, graph, selection, cycles, impact, simulation, UML, themes, reports, project switching, read-only scan, empty/loading/error states and four viewports",
  );
} finally {
  await browser?.close();
  child.kill();
  await rm(tmp, { recursive: true, force: true });
}
