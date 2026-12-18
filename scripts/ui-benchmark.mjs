// Production web bundle + release-profile Rust harness. Run from the repository root.
import { chromium } from "@playwright/test";
import { preview } from "vite";
import { spawn } from "node:child_process";
import { createInterface } from "node:readline";
import { resolve } from "node:path";
import { randomUUID } from "node:crypto";
import assert from "node:assert/strict";

const [, , dist, binary] = process.argv;
if (!dist || !binary)
  throw Error("Pass the built dist directory and the release harness binary.");
const local = "http://127.0.0.1:5191";
const service = spawn(resolve(binary), [], {
  stdio: ["pipe", "pipe", "inherit"],
});
const queue = [];
const web = await preview({
  configFile: false,
  build: { outDir: resolve(dist) },
  preview: { host: "127.0.0.1", port: 5191, strictPort: true },
});
const lines = createInterface({ input: service.stdout });
lines.on("line", (text) => queue.shift().resolve(JSON.parse(text)));
service.on("exit", () => {
  for (const entry of queue.splice(0))
    entry.reject(Error("Rust service terminated"));
});
function send(value) {
  return new Promise((resolve, reject) => {
    queue.push({ resolve, reject });
    service.stdin.write(JSON.stringify(value) + "\n");
  });
}
async function run(op, payload = {}, expected_revision) {
  const result = await send({
    op,
    payload,
    expected_revision,
    request_id: randomUUID(),
  });
  if (result.Err) throw Error(JSON.stringify(result.Err));
  return result.Ok;
}
let browser;
try {
  // Two independent bulk requests preserve graph validation in both QA versions.
  const nodes = Array.from({ length: 120 }, (_, i) => ({
    table: "knowledge_nodes",
    key: "$n" + i,
    data: { title: "درس " + i, sort_order: i },
  }));
  for (let i = 1; i < 120; i++)
    nodes.push({
      table: "knowledge_edges",
      data: {
        from_node_id: "$n" + Math.floor((i - 1) / 3),
        to_node_id: "$n" + i,
        edge_type: "prerequisite",
      },
    });
  await run("bulk", { entries: nodes }, (await run("health")).revision);
  const tasks = Array.from({ length: 80 }, (_, i) => ({
    table: "tasks",
    data: { title: "Task " + i, status: "todo", estimated_minutes: 15 },
  }));
  await run("bulk", { entries: tasks }, (await run("health")).revision);
  const revision = (await run("health")).revision;
  browser = await chromium.launch({
    executablePath: process.env.CHROMIUM || undefined,
  });
  console.log(
    "Chromium",
    browser.version(),
    "120 nodes, 119 edges, 80 tasks, no historical sessions",
  );
  const page = await browser.newPage({
    viewport: { width: 1366, height: 768 },
  });
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.route(/^https?:/, (r) => {
    if (new URL(r.request().url()).origin === local) return r.continue();
    errors.push("non-local request");
    return r.abort();
  });
  await page.exposeFunction("callRust", send);
  await page.addInitScript(() => {
    window.__TAURI_INTERNALS__ = {
      invoke: async (cmd, args) => {
        if (cmd !== "dispatch") throw Error(cmd);
        const r = await window.callRust(args.request);
        if (r.Err) throw r.Err;
        return r.Ok;
      },
    };
  });
  await page.goto(local + "/#/dashboard");
  await page.locator("main .art").first().waitFor({ timeout: 12000 });
  const timings = await page.evaluate(async () => {
    const views = {
      analytics: "main .heat",
      knowledge: ".react-flow__node",
      dashboard: "main .art",
    };
    const results = { analytics: [], knowledge: [], dashboard: [] };
    for (let n = 0; n <= 20; n++) {
      for (const [name, selector] of Object.entries(views)) {
        const link = document.querySelector('a[href="#/' + name + '"]');
        if (!link || document.querySelector(selector))
          throw Error("Unexpected route state for " + name);
        const start = performance.now();
        link.click();
        await new Promise((resolve, reject) => {
          const check = () => {
            if (performance.now() - start > 12000)
              return reject(Error("Timed out waiting for " + selector));
            const marker = document.querySelector(selector);
            if (
              marker &&
              marker.getClientRects().length &&
              (name !== "knowledge" ||
                document.querySelectorAll(selector).length === 120)
            ) {
              requestAnimationFrame(() =>
                requestAnimationFrame(() => resolve()),
              );
            } else requestAnimationFrame(check);
          };
          check();
        });
        results[name].push(Math.round((performance.now() - start) * 10) / 10);
      }
    }
    return results;
  });
  for (const [name, samples] of Object.entries(timings)) {
    const [first, ...warm] = samples;
    warm.sort((a, b) => a - b);
    console.log(
      name,
      "first",
      first,
      "warm p50",
      warm[9],
      "p95",
      warm[18],
      "ms",
      JSON.stringify(samples),
    );
  }
  assert.deepEqual(errors, []);
  assert.equal((await run("health")).revision, revision);
  console.log(
    "Stable revision, no renderer exceptions or external HTTP(S) requests observed.",
  );
} finally {
  await browser?.close();
  service.stdin.end();
  await new Promise((resolve) => web.httpServer.close(resolve));
}
