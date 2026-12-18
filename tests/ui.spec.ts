import { test, expect, type Page } from "@playwright/test";
import { spawn } from "node:child_process";
import { createInterface } from "node:readline";
import type { Command } from "../src/contracts/api";
const network = new WeakMap<Page, string[]>();
test.afterEach(async ({ page }) => {
  expect(network.get(page) ?? []).toEqual([]);
});
async function boot(page: Page, path = "settings") {
  const nonlocal: string[] = [];
  await page.route(/^https?:/, async (route) => {
    const u = new URL(route.request().url());
    if (!["localhost", "127.0.0.1", "[::1]"].includes(u.hostname)) {
      nonlocal.push(u.origin);
      await route.abort();
      return;
    }
    await route.continue();
  });
  network.set(page, nonlocal);
  const processHandle = spawn("src-tauri/target/debug/harness", [], {
    stdio: ["pipe", "pipe", "inherit"],
  });
  page.on("close", () => processHandle.kill());
  const queue: ((r: any) => void)[] = [];
  createInterface({ input: processHandle.stdout }).on("line", (l) =>
    queue.shift()?.(JSON.parse(l)),
  );
  await page.exposeFunction(
    "callRust",
    (r: Command) =>
      new Promise((resolve) => {
        queue.push(resolve);
        processHandle.stdin.write(JSON.stringify(r) + "\n");
      }),
  );
  await page.addInitScript(() => {
    const w = window as any;
    w.__TAURI_INTERNALS__ = {
      invoke: async (cmd: string, x: any) => {
        if (cmd !== "dispatch") throw Error(cmd);
        const r = await w.callRust(x.request);
        if (r.Err) throw r.Err;
        return r.Ok;
      },
    };
  });
  await page.goto("/#/" + path);
}
test("foundation", async ({ page }) => {
  await boot(page);
  await expect(page.locator("html")).toHaveAttribute("dir", "rtl");
  await page.getByLabel("زبان").selectOption("en");
  await page.getByText("ذخیره", { exact: true }).click();
  await expect(page.locator("html")).toHaveAttribute("dir", "ltr");
  await page.getByText("Add", { exact: true }).first().click();
  await page.getByLabel("Title *").fill("ریاضیات");
  await page.getByRole("dialog").getByText("Save").click();
  await expect(page.getByText("ریاضیات").first()).toBeVisible();
  await page.reload();
  await expect(page.getByText("ریاضیات").first()).toBeVisible();
});
test("annual draft", async ({ page }) => {
  await boot(page, "goals");
  await page.getByText("ذخیره پیش‌نویس").click();
  await page.getByText("پیش‌نمایش", { exact: true }).click();
  await expect(page.getByText("اعتبارسنجی پیش از انتشار")).toBeVisible();
  await page.getByText("نقشه زندگی").click();
  await expect(page.getByText("اکنون", { exact: false })).toBeVisible();
});
test("task to persisted completion", async ({ page }) => {
  await boot(page, "today");
  await page.getByText("افزودن", { exact: true }).first().click();
  await page.getByLabel("عنوان *").fill("حد و پیوستگی");
  await page.getByRole("dialog").getByText("ذخیره", { exact: true }).click();
  await page.getByText("✓ انجام شد").click();
  await page.getByText("بازگشایی").waitFor();
  await page.reload();
  await expect(page.getByText("بازگشایی")).toBeVisible();
});
test("focus and quick capture", async ({ page }) => {
  await boot(page, "focus");
  await page.getByText("شروع تمرکز").click();
  await expect(page.getByText("مکث")).toBeVisible();
  await page.getByText("+ صندوق ایده").click();
  await page.getByLabel("عنوان *").fill("ایده‌ی نو");
  await page.getByRole("dialog").getByText("ذخیره", { exact: true }).click();
  await page.waitForTimeout(1100);
  await page.getByText("پایان جلسه", { exact: true }).click();
  await expect(page.getByText("شروع تمرکز")).toBeVisible();
});
test("empty dashboard and all routes", async ({ page }) => {
  test.setTimeout(60000);
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await boot(page, "dashboard");
  await expect(page.getByText("ساخت برنامه سالانه")).toBeVisible();
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: "test-results/dashboard.png" });
  expect(await page.locator("nav a").count()).toBe(17);
  for (const width of [1024, 1366]) {
    await page.setViewportSize({ width, height: width === 1024 ? 720 : 768 });
    for (const link of await page.locator("nav a").all()) {
      await link.click();
      await expect(page.locator("main>h1")).toHaveText(
        (await link.getAttribute("title"))!,
      );
      await expect(page.locator("main section").first()).toBeVisible();
      await expect(page.getByRole("alert")).toHaveCount(0);
      expect(
        await page.evaluate(
          () => document.documentElement.scrollWidth <= innerWidth,
        ),
      ).toBeTruthy();
    }
  }
  expect(errors).toEqual([]);
});
test("keyboard Persian capture and search", async ({ page }) => {
  await boot(page, "dashboard");
  await page.locator("main section").first().waitFor();
  await page.keyboard.press("Control+n");
  await page.getByRole("dialog").getByLabel("عنوان").fill("كتاب ١۲");
  await page.keyboard.press("Enter");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await page.keyboard.press("Control+k");
  await page.getByRole("dialog").getByLabel("عنوان").fill("کتاب 12");
  await expect(
    page.getByRole("dialog").getByText("كتاب ١۲", { exact: false }),
  ).toBeVisible();
});
test("backup restore using typed confirmation", async ({ page }) => {
  test.setTimeout(40000);
  await boot(page, "settings");
  await page.getByText("پشتیبان تازه", { exact: true }).click();
  await page.getByText("بررسی و پیش‌نمایش", { exact: true }).first().click();
  const confirm = page.getByRole("dialog").getByText("تأیید جایگزینی");
  await expect(confirm).toBeDisabled();
  await page.getByLabel("Confirmation").fill("RESTORE");
  await expect(confirm).toBeEnabled();
  await Promise.all([page.waitForEvent("load"), confirm.click()]);
  await expect(page.getByText("پشتیبان تازه", { exact: true })).toBeVisible();
});
test("graph renders with worker and a real node", async ({ page }) => {
  test.setTimeout(30000);
  await boot(page, "knowledge");
  await page.getByText("+ مفاهیم", { exact: true }).click();
  await page.getByLabel("عنوان *").fill("مشتق");
  await page.getByRole("dialog").getByText("ذخیره", { exact: true }).click();
  await expect(page.locator(".react-flow__node").first()).toContainText("مشتق");
});
test("import, publish, accept and restart through JSON IPC", async ({
  page,
}) => {
  test.setTimeout(40000);
  await boot(page, "goals");
  page.on("dialog", (d) => d.accept());
  const doc = {
    schema_version: 1,
    kind: "axiom.plan",
    plan: {
      title: "برنامه",
      start_date: "2027-01-01",
      end_date: "2027-12-31",
      status: "draft",
    },
    areas: [{ key: "math", title: "ریاضی", allocation_bp: 10000 }],
    goals: [{ key: "g", area_key: "math", title: "جبر" }],
    milestones: [],
    knowledge_nodes: [],
    knowledge_edges: [],
    resources: [],
    task_templates: [
      {
        key: "t",
        area_key: "math",
        goal_key: "g",
        title: "معادله",
        estimated_minutes: 20,
        next_action: "تمرین",
      },
    ],
    capacity_profiles: [],
    calendar_events: [],
  };
  await page.locator("input[type=file]").setInputFiles({
    name: "plan.json",
    mimeType: "application/json",
    buffer: Buffer.from(JSON.stringify(doc)),
  });
  await page.getByText("اعتبارسنجی پیش از انتشار").waitFor();
  await page.getByText("ذخیره پیش‌نویس", { exact: true }).click();
  await expect(page.locator("main")).toHaveAttribute("aria-busy", "false");
  await page.getByText("اعتبارسنجی پیش از انتشار").click();
  await page.getByText("انتشار", { exact: true }).click();
  await page.getByText("V1", { exact: true }).waitFor();
  await page.locator('a[href="#/today"]').click();
  await page.getByText("پیشنهاد روز", { exact: true }).click();
  await page.getByLabel("تاریخ", { exact: true }).fill("1408/02/01");
  await page.getByLabel("شروع", { exact: true }).fill("09:00");
  await page.getByLabel("پایان", { exact: true }).fill("11:00");
  await page.getByText("پیشنهاد", { exact: true }).click();
  await page.getByText("تأیید برنامه", { exact: true }).click();
  await expect(page.getByText("تأیید برنامه", { exact: true })).toHaveCount(0);
  await page.reload();
  await expect(page.getByText("معادله", { exact: true }).first()).toBeVisible();
  await expect(page.getByRole("alert")).toHaveCount(0);
});
test("dashboard confirms the local zone and persists it", async ({ page }) => {
  await boot(page, "dashboard");
  const field = page.getByLabel("پیش از زمان‌بندی، منطقه زمانی را تأیید کنید");
  await field.fill("Asia/Tehran");
  await page.getByText("تأیید منطقه زمانی", { exact: true }).click();
  await expect(field).toHaveCount(0);
  await page.reload();
  await page.locator('a[href="#/settings"]').click();
  await expect(
    page.locator('input[value="Asia/Tehran"]').first(),
  ).toBeVisible();
});

test("seven day proposal persists and retains accepted days", async ({
  page,
}) => {
  await boot(page, "today");
  await page.getByText("پیشنهاد روز", { exact: true }).click();
  await page.getByLabel("پیشنهاد هفت روزه").check();
  const times = page.locator('main input[type="time"]');
  await times.nth(0).fill("09:00");
  await times.nth(1).fill("10:00");
  await page.getByText("پیشنهاد", { exact: true }).click();
  await expect(page.locator("main details summary")).toHaveCount(7);
  await page.getByText("تأیید برنامه", { exact: true }).click();
  await expect(page.locator("main details summary")).toHaveCount(0);
  await page.reload();
  await page.getByText("پیشنهاد روز", { exact: true }).click();
  await page.getByLabel("پیشنهاد هفت روزه").check();
  await page.getByText("پیشنهاد", { exact: true }).click();
  await expect(
    page.locator("main details summary").filter({ hasText: "حفظ برنامه" }),
  ).toHaveCount(7);
});

test("annual JSON download can be reopened as an unpublished draft", async ({
  page,
  context,
}) => {
  const doc = {
    schema_version: 1,
    kind: "axiom.plan",
    plan: {
      title: "Round trip",
      start_date: "2028-01-01",
      end_date: "2028-12-31",
      status: "draft",
    },
    areas: [{ key: "math", title: "A", allocation_bp: 10000 }],
    goals: [
      { key: "g", area_key: "math", title: "Root" },
      {
        key: "child",
        parent_key: "g",
        area_key: "math",
        title: "Child",
        metrics: [
          { key: "m", type: "count", title: "Outputs", baseline: 0, target: 4 },
        ],
      },
    ],
    milestones: [],
    resources: [],
    knowledge_nodes: [],
    knowledge_edges: [],
    task_templates: [],
    calendar_events: [],
    capacity_profiles: [],
    periods: [
      {
        key: "q1",
        goal_key: "g",
        title: "Q1",
        kind: "quarterly",
        start_date: "2028-01-01",
        end_date: "2028-03-31",
      },
    ],
    goal_dependencies: [
      { key: "dep", goal_key: "child", prerequisite_key: "g" },
    ],
  };
  await boot(page, "goals");
  const choose = async (p: Page, bytes: Buffer) => {
    await p.locator("input[type=file]").setInputFiles({
      name: "roundtrip.json",
      mimeType: "application/json",
      buffer: bytes,
    });
    await p.getByText("اعتبارسنجی پیش از انتشار").waitFor();
  };
  const exportDoc = async (p: Page) => {
    const down = p.waitForEvent("download");
    await p.getByRole("button", { name: /annual-plan/ }).click();
    const stream = await (await down).createReadStream();
    const parts: Buffer[] = [];
    for await (const part of stream) parts.push(Buffer.from(part));
    return Buffer.concat(parts);
  };
  await choose(page, Buffer.from(JSON.stringify(doc)));
  const bytes = await exportDoc(page);
  expect(JSON.parse(bytes.toString())).toEqual(doc);
  const other = await context.newPage();
  await boot(other, "goals");
  await choose(other, bytes);
  await other.getByText("ذخیره پیش‌نویس", { exact: true }).click();
  await other.getByText("اعتبارسنجی پیش از انتشار").waitFor();
  await other.reload();
  await other.getByText("Round trip", { exact: true }).first().waitFor();
  expect(JSON.parse((await exportDoc(other)).toString())).toEqual(doc);
  await expect(other.getByText("V1", { exact: true })).toHaveCount(0);
  await other.close();
});

test("archived negative result exports its evidence reference", async ({
  page,
}) => {
  await boot(page, "projects");
  const seed = await page.evaluate(async () => {
    const invoke = (window as any).callRust;
    const cmd = async (
      op: string,
      payload: Record<string, unknown>,
      expected_revision?: number,
    ) => {
      const response = await invoke({
        op,
        payload,
        request_id: crypto.randomUUID(),
        expected_revision,
      });
      if (response.Err) throw new Error(JSON.stringify(response.Err));
      return response.Ok;
    };
    const save = async (
      table: string,
      data: Record<string, unknown>,
      id?: string,
    ) => cmd("save", { table, data, id }, (await cmd("health", {})).revision);
    const project = await save("projects", {
      title: "scope",
      project_type: "research",
      status: "draft",
    });
    const trial = await save("experiments", {
      title: "trial",
      project_id: project,
    });
    const ref = await save("resources", { title: "record", kind: "file" });
    const row = {
      experiment_id: trial,
      metric_name: "distance",
      value: 0,
      unit: "m",
      notes: "null result",
      next_action: "replicate",
      resource_id: ref,
      observed_date: "2025-01-01",
      outcome: "negative",
    };
    await save("experiment_results", row);
    await save("projects", { status: "archived" }, project);
    return row;
  });
  await page.reload();
  await page.getByRole("button", { name: "نتایج", exact: true }).click();
  const down = page.waitForEvent("download");
  await page.getByText("JSON ↓", { exact: true }).click();
  const stream = await (await down).createReadStream();
  const parts: Buffer[] = [];
  for await (const piece of stream) parts.push(Buffer.from(piece));
  const rows = JSON.parse(Buffer.concat(parts).toString());
  expect(rows).toHaveLength(1);
  expect(rows[0]).toMatchObject(seed);
});

test("navigation shortcuts and uncertainty on a clean workspace", async ({
  page,
}) => {
  await boot(page, "dashboard");
  await expect(page.getByText("گام پیشنهادی", { exact: true })).toBeVisible();
  await expect(page.getByText(/داده کافی نیست/).first()).toBeVisible();
  for (const [key, route] of [
    ["3", "analytics"],
    ["2", "knowledge"],
    ["1", "dashboard"],
  ]) {
    await page.keyboard.press("Control+Shift+Digit" + key);
    await expect(page).toHaveURL(new RegExp("#/" + route + "$"));
    await expect(page.locator("main section").first()).toBeVisible();
    await expect(page.getByRole("alert")).toHaveCount(0);
  }
});
test("batch priority and undo through the task workspace", async ({ page }) => {
  await boot(page, "today");
  await page.getByText("افزودن", { exact: true }).first().click();
  await page.getByLabel("عنوان *").fill("نمونه آزمون");
  await page.getByRole("dialog").getByText("ذخیره", { exact: true }).click();
  await page.getByLabel("انتخاب گروهی").check();
  await page.getByText("تغییر اولویت", { exact: true }).click();
  await page.getByText("واگرد آخرین تغییر گروهی", { exact: true }).click();
  await expect(
    page.getByText("واگرد آخرین تغییر گروهی", { exact: true }),
  ).toHaveCount(0);
  await expect(page.getByRole("alert")).toHaveCount(0);
});

async function requestService(page: Page, op: string, payload: object = {}) {
  return page.evaluate(
    async ({ op, payload }) => {
      const send = (window as any).callRust;
      const cmd = async (name: string, data: object, revision?: number) => {
        const response = await send({
          op: name,
          payload: data,
          request_id: crypto.randomUUID(),
          expected_revision: revision,
        });
        if (response.Err) throw Error(JSON.stringify(response.Err));
        return response.Ok;
      };
      return cmd(op, payload, (await cmd("health", {})).revision);
    },
    { op, payload },
  );
}

test("Atlas follows a prerequisite across pages and preserves an unassessed root", async ({
  page,
}) => {
  await boot(page, "knowledge");
  const entries: object[] = Array.from({ length: 521 }, (_, i) => ({
    key: "$n" + i,
    table: "knowledge_nodes",
    data: { title: "Unit " + String(i).padStart(3, "0"), sort_order: i },
  }));
  entries.push({
    table: "knowledge_edges",
    data: {
      from_node_id: "$n0",
      to_node_id: "$n520",
      edge_type: "prerequisite",
      required_level: 3,
    },
  });
  await requestService(page, "bulk", { entries });
  await page.reload();
  const target = page.locator("article").filter({ hasText: "Unit 520" });
  const q = page.locator("main input[type=search]").first();
  await q.fill("Unit 520");
  await page.getByRole("button", { name: "جست‌وجوی کل اطلس" }).click();
  await target.getByRole("button", { name: "مسیر کامل و شواهد" }).click();
  await target.getByRole("button", { name: /پیش‌نیاز بعدی.*Unit 000/ }).click();
  await expect(
    page.getByRole("button", { name: /Unit 000 · —/ }),
  ).toBeVisible();
  await expect(page.getByRole("alert")).toHaveCount(0);
});

test("five review periods preview, save, reload and create exactly one follow-up", async ({
  page,
}) => {
  await boot(page, "reviews");
  for (const [i, kind] of [
    "daily",
    "weekly",
    "monthly",
    "quarterly",
    "annual",
  ].entries()) {
    await page.locator("main section .form select").first().selectOption(kind);
    await page
      .getByLabel("گام بعد", { exact: true })
      .first()
      .fill("follow-" + kind);
    await page
      .getByRole("button", { name: "پیش‌نمایش", exact: true })
      .first()
      .click();
    const box = page.getByLabel(/ایجاد کار پیگیری/);
    await expect(box).toBeVisible();
    if (kind === "weekly") await box.check();
    else await box.uncheck();
    await page.getByRole("button", { name: "ثبت نسخه", exact: true }).click();
    await expect(page.getByRole("button", { name: /نسخه چاپی/ })).toHaveCount(
      i + 1,
    );
  }
  await page.reload();
  await expect(page.getByRole("button", { name: /نسخه چاپی/ })).toHaveCount(5);
  const tasks = await requestService(page, "list", { table: "tasks" });
  expect(tasks.items.map((r: { title: string }) => r.title)).toEqual([
    "follow-weekly",
  ]);
});

test("recovery shows the entire overdue set without modifying the workspace", async ({
  page,
}) => {
  await boot(page, "recovery");
  await requestService(page, "bulk", {
    entries: Array.from({ length: 126 }, (_, i) => ({
      table: "tasks",
      data: {
        title: "late-" + i,
        status: "todo",
        due_date: "2022-01-01",
        estimated_minutes: 15,
      },
    })),
  });
  const before = await requestService(page, "health");
  await page.reload();
  await expect(page.getByText("126 عقب‌افتاده", { exact: true })).toBeVisible();
  const more = page.getByRole("button", { name: "+ 25", exact: true });
  for (let i = 0; i < 5; i++) await more.click();
  await expect(more).toBeDisabled();
  await expect(page.getByText("126 – 126", { exact: true })).toBeVisible();
  expect((await requestService(page, "health")).revision).toBe(before.revision);
});

test("publication validation waits for a pending draft transaction", async ({
  page,
}) => {
  await boot(page, "goals");
  await page.getByText("پیش‌نمایش", { exact: true }).click();
  const validate = page.getByText("اعتبارسنجی پیش از انتشار");
  await expect(validate).toBeEnabled();
  // Hold delivery of the real SQLite response. Never synthesize a success.
  await page.evaluate(() => {
    const w = window as any;
    const original = w.callRust;
    const gate = new Promise<void>((resolve) => {
      w.releaseDraft = resolve;
    });
    w.callRust = async (request: Command) => {
      const reply = await original(request);
      if (request.op === "draft") await gate;
      return reply;
    };
  });
  await page.getByText("ذخیره پیش‌نویس", { exact: true }).click();
  await expect(validate).toBeDisabled();
  await page.evaluate(() => (window as any).releaseDraft());
  await expect(validate).toBeEnabled();
  await expect(page.getByRole("alert")).toHaveCount(0);
});

test("daily task filters search beyond the first hundred and clear cleanly", async ({
  page,
}) => {
  await boot(page, "today");
  const entries = Array.from({ length: 110 }, (_, i) => ({
    table: "tasks",
    data: { title: "row " + i, status: "todo", sort_order: i },
  }));
  entries.push({
    table: "tasks",
    data: { title: "كتاب ١٢", status: "blocked", sort_order: 120 },
  });
  await requestService(page, "bulk", { entries });
  await page.reload();
  await page
    .getByRole("button", { name: "مسدود", exact: true })
    .first()
    .click();
  await expect(
    page.getByText("كتاب ١٢", { exact: true }).first(),
  ).toBeVisible();
  const search = page
    .locator("section")
    .filter({ has: page.getByRole("heading", { name: "کارها", exact: true }) })
    .getByRole("searchbox")
    .first();
  await search.fill("ناموجود");
  await expect(page.getByText("كتاب ١٢", { exact: true })).toHaveCount(0);
  await search.fill("کتاب 12");
  await expect(
    page.getByText("كتاب ١٢", { exact: true }).first(),
  ).toBeVisible();
  await search.clear();
  await expect(
    page.getByText("كتاب ١٢", { exact: true }).first(),
  ).toBeVisible();
});

test("dashboard opens the actual deadline and changes the report range without writing", async ({
  page,
}) => {
  await boot(page, "dashboard");
  const id = await requestService(page, "save", {
    table: "tasks",
    data: {
      title: "open-source-task",
      next_action: "source-step",
      due_date: "2027-01-02",
      status: "todo",
      estimated_minutes: 15,
    },
  });
  const rev = (await requestService(page, "health")).revision;
  await page.reload();
  const range = page.getByRole("button", { name: "۳۰ روز", exact: true });
  const dates = range.locator("..").locator("[aria-live]");
  const initial = await dates.innerText();
  await range.click();
  await expect(range).toHaveAttribute("aria-pressed", "true");
  await expect(dates).not.toHaveText(initial);
  await expect(dates).not.toContainText("در حال خواندن");
  await page
    .getByRole("button", { name: /open-source-task/ })
    .first()
    .click();
  const sheet = page.getByRole("dialog");
  await expect(sheet).toContainText(id);
  await expect(sheet).toContainText("source-step");
  await page.keyboard.press("Escape");
  expect((await requestService(page, "health")).revision).toBe(rev);
});

test("Atlas filters the full ordered path and renders a bounded history window", async ({
  page,
}) => {
  await boot(page, "knowledge");
  const entries: object[] = Array.from({ length: 33 }, (_, i) => ({
    table: "knowledge_nodes",
    key: "$n" + i,
    data: { title: "Root-" + i, sort_order: i },
  }));
  for (let i = 1; i <= 32; i++)
    entries.push({
      table: "knowledge_edges",
      data: {
        from_node_id: "$n" + (i - 1),
        to_node_id: "$n" + i,
        edge_type: "prerequisite",
      },
    });
  await requestService(page, "bulk", { entries });
  await page.reload();
  await page.getByRole("button", { name: "فهرست مفاهیم بعدی" }).click();
  const target = page.locator("article").filter({ hasText: "Root-32" });
  await target.getByRole("button", { name: "مسیر کامل و شواهد" }).click();
  await expect(target.getByText(/Root-31 · — \/ 3/)).toHaveCount(0);
  await target.getByRole("button", { name: "مسیر بعدی" }).click();
  await expect(target.getByText(/Root-31 · — \/ 3/)).toBeVisible();
  await target.getByLabel("جست‌وجوی مسیر").fill("Root-12");
  await target.getByLabel("فقط پیش‌نیازهای ناقص").check();
  await expect(target.getByText(/Root-12 · — \/ 3/)).toBeVisible();
  await expect(target.getByRole("button", { name: "مسیر بعدی" })).toHaveCount(
    0,
  );
});

test("a persisted bilingual note renders safe offline math and exports its exact Markdown", async ({
  page,
}) => {
  await boot(page, "study");
  const body =
    "**بررسی** عَرَبِيّ\n\n$$x^2+1$$\n\n<script>window.noteInjected=true</script><img src=x onerror='window.noteInjected=true'>";
  const resource_id = await requestService(page, "save", {
    table: "resources",
    data: { title: "Textbook", kind: "book" },
  });
  const node_id = await requestService(page, "save", {
    table: "knowledge_nodes",
    data: { title: "Exercise" },
  });
  await requestService(page, "save", {
    table: "notes",
    data: { title: "توضیح", body_md: body, resource_id, node_id },
  });
  await page.reload();
  await page
    .getByRole("button", { name: "یادداشت‌ها", exact: true })
    .first()
    .click();
  const preview = page.locator(".markdown").first();
  await expect(preview).toHaveCSS("direction", "rtl");
  await expect(preview.locator("strong")).toHaveText("بررسی");
  await expect(preview).toContainText("عَرَبِيّ");
  await expect(preview.locator('bdi[dir="ltr"] .katex')).toBeVisible();
  await expect(preview.locator("img,script,[onerror]")).toHaveCount(0);
  expect(
    await page.evaluate(() => (window as any).noteInjected),
  ).toBeUndefined();
  const file = page.waitForEvent("download");
  await page.getByText("Markdown ↓", { exact: true }).click();
  const stream = await (await file).createReadStream();
  const parts: Buffer[] = [];
  for await (const chunk of stream) parts.push(Buffer.from(chunk));
  expect(Buffer.concat(parts).toString()).toBe(body);
});

test("Atlas shows replacement mastery, self-report and dated review independently", async ({
  page,
}) => {
  await boot(page, "knowledge");
  const save = (table: string, data: object) =>
    requestService(page, "save", { table, data });
  const node_id = await save("knowledge_nodes", { title: "Reasoning" });
  await save("mastery_evidence", {
    node_id,
    claimed_level: 5,
    evidence_kind: "self",
    effective_date: "2025-01-03",
    notes: "own estimate",
  });
  await page.reload();
  const node = page.locator("article").filter({ hasText: "Reasoning" });
  await expect(node.getByText("Reasoning · —", { exact: true })).toBeVisible();
  for (const level of [2, 3]) {
    const day = "2025-01-0" + (level - 1);
    const assessment_id = await save("assessments", {
      node_id,
      title: "exam-" + level,
      type: "exam",
      assessed_date: day,
      rubric: "proof",
      source: "paper",
      result: "pass",
    });
    await save("mastery_evidence", {
      node_id,
      assessment_id,
      verified: 1,
      claimed_level: level,
      effective_date: day,
      evidence_kind: "assessment",
      notes: "argument-" + level,
    });
  }
  const id = await save("review_items", { node_id, due_date: "2025-01-03" });
  await requestService(page, "grade", { id, outcome: "good" });
  const today = (await requestService(page, "state", { route: "knowledge" }))
    .today;
  await page.reload();
  await expect(node.getByText("Reasoning · 3", { exact: true })).toBeVisible();
  await expect(node.locator("small").first()).toContainText("2025-01-02");
  await expect(node.locator("small").first()).toContainText(
    "آخرین مرور " + today,
  );
  await node.getByRole("button", { name: "مسیر کامل و شواهد" }).click();
  await expect(node.getByText(/خوداظهاری · own estimate/)).toBeVisible();
  for (const level of [2, 3])
    await expect(
      node.getByText(
        new RegExp("exam-" + level + " · " + level + " · argument-" + level),
      ),
    ).toBeVisible();
});

test("a solved problem can be retried twice without overwriting the earlier attempt", async ({
  page,
}) => {
  await boot(page, "study");
  const original = await requestService(page, "save", {
    table: "problem_records",
    data: {
      title: "Lemma",
      reference_text: "p.14",
      status: "solved",
      solution_md: "first proof",
      independent: 0,
    },
  });
  await page.reload();
  await page.getByRole("button", { name: "دفتر مسئله", exact: true }).click();
  const dialog = page.getByRole("dialog");
  for (const step of [1, 2]) {
    await page.getByRole("button", { name: "تلاش تازه" }).first().click();
    await expect(dialog.getByLabel("ارجاع")).toHaveValue("p.14");
    await expect(dialog.getByLabel("وضعیت")).toHaveValue("retry");
    await expect(dialog.getByLabel("شناسه یکتای مسئله")).toHaveValue(original);
    await dialog.getByLabel("تلاش", { exact: true }).fill("attempt " + step);
    await dialog.getByLabel("نوع اشتباه").fill(step === 1 ? "sign" : "algebra");
    const independent = dialog.getByRole("combobox", {
      name: "مستقل",
      exact: true,
    });
    await expect(independent).toHaveValue("");
    await independent.selectOption("1");
    if (step === 2) {
      await dialog.getByLabel("راه‌حل").fill("revised proof");
      await dialog.getByLabel("وضعیت").selectOption("solved");
    }
    await dialog.getByRole("button", { name: "ذخیره", exact: true }).click();
    await expect(dialog).toHaveCount(0);
    await expect(page.getByRole("button", { name: "تلاش تازه" })).toHaveCount(
      step + 1,
    );
  }
  await page.reload();
  const rows = (
    await requestService(page, "list", { table: "problem_records" })
  ).items;
  expect(rows).toHaveLength(3);
  expect(rows).toEqual(
    expect.arrayContaining([
      expect.objectContaining({
        id: original,
        solution_md: "first proof",
        status: "solved",
      }),
      expect.objectContaining({
        unique_problem_key: original,
        attempt_md: "attempt 1",
        error_type: "sign",
        status: "retry",
      }),
      expect.objectContaining({
        unique_problem_key: original,
        solution_md: "revised proof",
        error_type: "algebra",
        status: "solved",
      }),
    ]),
  );
  expect(
    (await requestService(page, "state", { route: "study" })).atlas.exercises,
  ).toEqual({ unique_count: 1, independent: 2, assisted: 1, unclassified: 0 });
});

test("Atlas template previews and cancels, edits and commits a new unassessed path", async ({
  page,
}) => {
  await boot(page, "knowledge");
  await page.getByText("قالب قابل ویرایش", { exact: true }).click();
  await page.getByRole("button", { name: "نمونهٔ جبر خطی" }).click();
  const concepts = page.getByLabel("مفاهیم قالب");
  await expect(concepts).toHaveValue("بردارها\nفضای برداری\nپایه");
  await concepts.fill("Alpha\nBeta\nGamma");
  const rev = (await requestService(page, "health")).revision;
  const preview = page.getByRole("button", { name: "پیش‌نمایش قالب" });
  await preview.click();
  const modal = page.getByRole("dialog");
  await expect(modal).toContainText("Beta");
  await page.keyboard.press("Escape");
  expect((await requestService(page, "health")).revision).toBe(rev);
  await preview.click();
  await modal.getByText("تأیید ورود", { exact: true }).click();
  await expect(modal).toHaveCount(0);
  await page.reload();
  const last = page.locator("article").filter({ hasText: "Gamma" });
  await expect(last.getByText("Gamma · —", { exact: true })).toBeVisible();
  await last.getByRole("button", { name: "مسیر کامل و شواهد" }).click();
  await expect(last).toContainText("Alpha · — / 3");
  await expect(last).toContainText("Beta · — / 3");
  const exported = await requestService(page, "graph_export");
  expect(exported.nodes).toHaveLength(3);
  expect(exported.edges).toHaveLength(2);
});

test("Atlas downloads references and imports them into a distinct workspace only after mapping", async ({
  page,
  context,
}) => {
  await boot(page, "knowledge");
  const save = (target: Page, table: string, data: object) =>
    requestService(target, "save", { table, data });
  const area_id = await save(page, "life_areas", { title: "Source area" });
  const resource_id = await save(page, "resources", {
    kind: "book",
    title: "Source book",
    notes_md: "sensitive notes",
  });
  await save(page, "knowledge_nodes", {
    title: "Transfer",
    area_id,
    resource_id,
  });
  await page.reload();
  await page.getByLabel("عنوان حوزه و منبع برای تطبیق").check();
  const down = page.waitForEvent("download");
  await page.getByText("JSON ↓", { exact: true }).click();
  const stream = await (await down).createReadStream();
  const parts: Buffer[] = [];
  for await (const chunk of stream) parts.push(Buffer.from(chunk));
  const buffer = Buffer.concat(parts);
  for (const secret of [area_id, resource_id, "sensitive notes"])
    expect(buffer.toString()).not.toContain(secret);
  const other = await context.newPage();
  try {
    await boot(other, "knowledge");
    const a = await save(other, "life_areas", { title: "Destination area" });
    const b = await save(other, "resources", {
      kind: "book",
      title: "Destination book",
    });
    await other.reload();
    await other.locator('input[type="file"]').setInputFiles({
      name: "atlas.json",
      mimeType: "application/json",
      buffer,
    });
    const modal = other.getByRole("dialog");
    const confirm = modal.getByText("تأیید ورود", { exact: true });
    await expect(confirm).toBeDisabled();
    await modal.getByRole("combobox", { name: /Source area/ }).selectOption(a);
    await expect(confirm).toBeDisabled();
    await modal.getByRole("combobox", { name: /Source book/ }).selectOption(b);
    await confirm.click();
    await expect(modal).toHaveCount(0);
    await other.reload();
    expect(
      (await requestService(other, "list", { table: "knowledge_nodes" })).items,
    ).toEqual([
      expect.objectContaining({
        title: "Transfer",
        area_id: a,
        resource_id: b,
      }),
    ]);
    expect(network.get(other)).toEqual([]);
  } finally {
    await other.close();
  }
});

test("keyboard virtual table reaches both ends of a dense page and opens real evidence", async ({
  page,
}) => {
  await boot(page, "knowledge");
  const entries: object[] = Array.from({ length: 500 }, (_, i) => ({
    table: "knowledge_nodes",
    key: "$k" + i,
    data: { title: "Node-" + i, sort_order: i, x: 0, y: i * 110 },
  }));
  entries.push({
    table: "knowledge_edges",
    data: {
      from_node_id: "$k0",
      to_node_id: "$k499",
      edge_type: "prerequisite",
    },
  });
  await requestService(page, "bulk", { entries });
  const rev = (await requestService(page, "health")).revision;
  await page.reload();
  await page.getByRole("button", { name: "نمای جدول", exact: true }).click();
  const grid = page.getByRole("grid", { name: "جدول مفاهیم" });
  await expect(grid).toHaveAttribute("aria-rowcount", "501");
  await expect(grid.getByText("Node-0", { exact: true })).toBeVisible();
  expect(await grid.getByRole("row").count()).toBeLessThan(20);
  await grid.press("End");
  await expect(grid.getByRole("row", { selected: true })).toContainText(
    "Node-499",
  );
  await expect(grid.getByText("Node-0", { exact: true })).toHaveCount(0);
  await grid.press("Enter");
  await expect(page.getByText(/Node-0 · — \/ 3/)).toBeVisible();
  await grid.press("Home");
  await expect(grid.getByRole("row", { selected: true })).toContainText(
    "Node-0",
  );
  await grid.press("ArrowDown");
  await expect(grid.getByRole("row", { selected: true })).toContainText(
    "Node-1",
  );
  await grid.press("PageDown");
  await expect(grid.getByRole("row", { selected: true })).toContainText(
    "Node-9",
  );
  expect((await requestService(page, "health")).revision).toBe(rev);
});
