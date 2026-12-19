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
  // Let the Rust harness close SQLite and drop its temporary profile.
  page.once("close", () => processHandle.stdin.end());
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

test("switching two multi-year scenarios opens source details without changing strategy", async ({
  page,
}) => {
  await boot(page, "roadmap");
  const save = (data: object) =>
    requestService(page, "save", { table: "visions", data });
  const a = await save({
    title: "Foundation",
    horizon_start: "2027-02-03",
    status: "confirmed",
    scenario: "Graduate",
  });
  const b = await save({
    title: "Research",
    horizon_start: "2030-02-03",
    horizon_end: "2031-02-03",
    why: "Compare results",
    outputs: "Data export",
    risk: "Incomplete samples",
    next_action: "Read papers",
    prerequisite: a,
    status: "possible",
    scenario: "Alternative",
  });
  const open = await save({
    title: "Deferred",
    status: "deferred",
    scenario: "Alternative",
  });
  const rev = (await requestService(page, "health")).revision;
  await page.reload();
  const scenarios = page.getByRole("combobox", { name: "سناریو", exact: true });
  const item = (id: string) => page.locator('details[id="vision-' + id + '"]');
  await expect(item(open)).toContainText("TBD");
  for (const name of ["ماه", "فصل", "سال"]) {
    const zoom = page.getByRole("button", { name, exact: true });
    await zoom.click();
    await expect(zoom).toHaveClass(/chosen/);
    await expect(
      page.getByRole("button", { name: /Research ·/ }),
    ).toBeVisible();
  }
  await scenarios.selectOption("Graduate");
  await expect(item(a)).toBeVisible();
  await expect(item(b)).toHaveCount(0);
  await scenarios.selectOption("Alternative");
  await expect(item(a)).toHaveCount(0);
  await page.getByRole("button", { name: /Research ·/ }).click();
  await expect(item(b)).toHaveAttribute("open", "");
  for (const field of [
    "Compare results",
    "Data export",
    "Incomplete samples",
    "Read papers",
    "Foundation",
  ])
    await expect(item(b).getByText(field, { exact: false })).toBeVisible();
  await item(b).getByRole("button", { name: "اهداف", exact: true }).click();
  await expect(page).toHaveURL(/#\/goals$/);
  expect((await requestService(page, "health")).revision).toBe(rev);
});

test("dashboard widget preferences survive reload and the latest backup indicator uses a real file", async ({
  page,
}) => {
  await boot(page, "dashboard");
  const headings = page.locator(".widgets h2");
  const stamp = page.getByText(/آخرین فایل پشتیبان/);
  await expect(headings).toHaveCount(4);
  const original = await headings.allTextContents();
  await expect(stamp).toContainText("—");
  await requestService(page, "backup");
  await page.reload();
  await expect(stamp).toBeVisible();
  await expect(stamp).not.toContainText("—");
  await page.locator('a[href="#/settings"]').click();
  await page.getByLabel("ترتیب معکوس کارت‌ها").check();
  await page.getByLabel("پنهان کردن حوزه‌ها").check();
  await page.getByText("ذخیره", { exact: true }).click();
  await expect(page.locator("main")).toHaveAttribute("aria-busy", "false");
  await page.locator('a[href="#/dashboard"]').click();
  await expect(headings).toHaveCount(3);
  await page.reload();
  await expect(headings).toHaveText(
    original.filter((title) => title !== "حوزه‌ها").reverse(),
  );
  await expect(stamp).not.toContainText("—");
});

test("idea archive, search, explicit conversion and subsequent export preserve the source", async ({
  page,
}) => {
  await boot(page, "ideas");
  const save = (title: string) =>
    requestService(page, "save", {
      table: "ideas",
      data: { title, status: "inbox" },
    });
  const archive = await save("Archive test");
  const convert = await save("Candidate test");
  await page.reload();
  const row = (title: string) =>
    page
      .locator("article")
      .filter({ has: page.getByText(title, { exact: true }) })
      .first();
  await row("Archive test")
    .getByRole("button", { name: "ویرایش", exact: true })
    .click();
  const dialog = page.getByRole("dialog");
  await dialog
    .getByRole("combobox", { name: "وضعیت *", exact: true })
    .selectOption("archived");
  await dialog.getByRole("button", { name: "ذخیره", exact: true }).click();
  await expect(dialog).toHaveCount(0);
  expect(
    (await requestService(page, "record", { table: "ideas", id: archive }))
      .status,
  ).toBe("archived");
  await page.keyboard.press("Control+k");
  await dialog.getByLabel("عنوان").fill("Archive test");
  await expect(dialog.getByText(/Archive test/)).toBeVisible();
  await page.keyboard.press("Escape");
  const action = row("Candidate test").getByRole("button", {
    name: "تبدیل به پروژه",
  });
  page.once("dialog", (d) => d.dismiss());
  await action.click();
  expect(
    (await requestService(page, "list", { table: "projects" })).items,
  ).toHaveLength(0);
  const decisions: string[] = [];
  page.on("dialog", async (d) => {
    decisions.push(d.message());
    if (d.message().includes("اکنون فعال")) await d.dismiss();
    else await d.accept();
  });
  await action.click();
  await expect(action).toHaveCount(0);
  expect(decisions.some((text) => text.includes("این ایده"))).toBe(true);
  expect(decisions.some((text) => text.includes("اکنون فعال"))).toBe(true);
  await page.reload();
  const source = await requestService(page, "record", {
    table: "ideas",
    id: convert,
  });
  expect(source.status).toBe("converted");
  const projects = (await requestService(page, "list", { table: "projects" }))
    .items;
  expect(projects).toEqual([
    expect.objectContaining({
      id: source.converted_project_id,
      status: "draft",
    }),
  ]);
  const down = page.waitForEvent("download");
  await page.getByText("JSON ↓", { exact: true }).click();
  const stream = await (await down).createReadStream();
  const parts: Buffer[] = [];
  for await (const chunk of stream) parts.push(Buffer.from(chunk));
  expect(JSON.parse(Buffer.concat(parts).toString())).toEqual(
    expect.arrayContaining([
      expect.objectContaining({
        id: convert,
        converted_project_id: projects[0].id,
      }),
      expect.objectContaining({ id: archive, status: "archived" }),
    ]),
  );
});

test("custom eight-stage review settings cap the daily workload without losing overdue cards", async ({
  page,
}) => {
  await boot(page, "settings");
  const days = "2,5,9,17,35,66,98,190";
  await page.getByLabel("فاصله مرور (۸ عدد با ویرگول)").fill(days);
  await page.getByLabel("سقف مرور روزانه").fill("1");
  await page.getByText("ذخیره", { exact: true }).click();
  await expect(page.locator("main")).toHaveAttribute("aria-busy", "false");
  await page.reload();
  await expect(page.getByLabel("فاصله مرور (۸ عدد با ویرگول)")).toHaveValue(
    days,
  );
  const today = (await requestService(page, "state", { route: "study" })).today;
  for (const front of ["سُؤال", "پرسش"])
    await requestService(page, "save", {
      table: "review_items",
      data: { front, due_date: "2025-01-01" },
    });
  await page.locator('a[href="#/study"]').click();
  const tab = page.getByRole("button", { name: "مرور فاصله‌دار", exact: true });
  await tab.click();
  await page.getByRole("button", { name: "نمایش پاسخ", exact: true }).click();
  await page.getByRole("button", { name: "خوب", exact: true }).click();
  await expect(page.getByText(/سقف مرور امروز پر شده/)).toBeVisible();
  await page.reload();
  await tab.click();
  await expect(page.getByText(/سقف مرور امروز پر شده/)).toBeVisible();
  const rows = (await requestService(page, "list", { table: "review_items" }))
    .items;
  expect(rows).toHaveLength(2);
  const next = new Date(Date.parse(today + "T00:00:00Z") + 2 * 86400000)
    .toISOString()
    .slice(0, 10);
  expect(rows.find((r: any) => r.stage === 1)).toEqual(
    expect.objectContaining({ due_date: next, policy_version: 2 }),
  );
  expect(rows.find((r: any) => r.stage === 0).due_date).toBe("2025-01-01");
});

test("a published synthetic mission starts its recommended task from a populated dashboard", async ({
  page,
}) => {
  await boot(page, "dashboard");
  const now = new Date(
    (await requestService(page, "state", { route: "dashboard" })).now,
  );
  await requestService(page, "settings", {
    locale: "fa",
    timezone: now.getUTCHours() < 10 ? "UTC" : "Pacific/Honolulu",
  });
  const today = (await requestService(page, "state", { route: "dashboard" }))
    .today;
  const year = today.slice(0, 4);
  const bounds = { start_date: year + "-01-01", end_date: year + "-12-31" };
  const doc = {
    schema_version: 1,
    kind: "axiom.plan",
    plan: { title: "Fixture mission", ...bounds, status: "draft" },
    areas: [{ key: "one", title: "Fixture area", allocation_bp: 10000 }],
    seasons: [{ key: "phase", title: "Fixture phase", ...bounds }],
    goals: [
      {
        key: "g",
        area_key: "one",
        title: "Fixture goal",
        why: "Show evidence",
      },
    ],
    milestones: [],
    knowledge_nodes: [],
    knowledge_edges: [],
    resources: [],
    capacity_profiles: [],
    calendar_events: [],
    task_templates: [
      {
        key: "t",
        area_key: "one",
        goal_key: "g",
        title: "Solve fixture",
        estimated_minutes: 20,
        next_action: "Write lemma",
      },
    ],
  };
  await requestService(page, "draft", { doc });
  const version = await requestService(page, "publish");
  const input = {
    date: today,
    start: "15:00",
    end: "16:00",
    reserve: 0,
    mode: "standard",
  };
  const proposal = await requestService(page, "proposal", input);
  await requestService(page, "accept", { input, proposal });
  const data = await requestService(page, "dashboard");
  expect(data.mission.title).toBe("Fixture mission");
  expect(data.navigation.version).toBe(version);
  expect(data.tasks).toHaveLength(1);
  expect(data.navigation.recommended.id).toBe(data.tasks[0].id);
  await page.reload();
  await expect(page.locator(".hero")).toContainText("Fixture phase");
  await expect(page.locator(".hero")).toContainText("Write lemma");
  await expect(page.locator(".widgets")).toContainText("Fixture area");
  await page
    .getByRole("button", { name: "شروع گام پیشنهادی", exact: true })
    .click();
  await expect(page).toHaveURL(/#\/focus$/);
  const state = await requestService(page, "state", { route: "focus" });
  expect(state.focus.task_id).toBe(data.tasks[0].id);
  expect((await requestService(page, "dashboard")).navigation.version).toBe(
    version,
  );
});

test("Atlas zoom, collapse and persisted drag apply to the selected real node", async ({
  page,
}) => {
  await boot(page, "knowledge");
  await requestService(page, "bulk", {
    entries: [
      {
        table: "knowledge_nodes",
        key: "$src",
        data: { title: "Ancestor", x: 0, y: 0, sort_order: 1 },
      },
      {
        table: "knowledge_nodes",
        key: "$dst",
        data: { title: "Descendant", x: 0, y: 150, sort_order: 2 },
      },
      {
        table: "knowledge_edges",
        data: {
          from_node_id: "$src",
          to_node_id: "$dst",
          edge_type: "prerequisite",
        },
      },
    ],
  });
  const id = (await requestService(page, "atlas_page")).nodes[0].id;
  await page.reload();
  const src = page.locator(".react-flow__node").filter({ hasText: "Ancestor" });
  const dst = page
    .locator(".react-flow__node")
    .filter({ hasText: "Descendant" });
  await expect(dst).toBeVisible();
  await expect(page.locator(".react-flow__minimap")).toBeVisible();
  const viewport = page.locator(".react-flow__viewport");
  const old = await viewport.getAttribute("style");
  await page.locator(".react-flow__controls-zoomout").press("Enter");
  await expect(viewport).not.toHaveAttribute("style", old!);
  await src.dblclick();
  await expect(dst).toHaveCount(0);
  await src.dblclick();
  await expect(dst).toBeVisible();
  const point = (await src.boundingBox())!;
  await page.mouse.move(point.x + 30, point.y + 10);
  await page.mouse.down();
  await page.mouse.move(point.x + 95, point.y + 20, { steps: 8 });
  await page.mouse.up();
  await expect
    .poll(
      async () =>
        (await requestService(page, "record", { table: "knowledge_nodes", id }))
          .x,
    )
    .toBeGreaterThan(0);
  const after = await requestService(page, "record", {
    table: "knowledge_nodes",
    id,
  });
  await page.reload();
  await expect(src).toBeVisible();
  expect((await requestService(page, "atlas_page")).nodes[0]).toMatchObject({
    id,
    x: after.x,
    y: after.y,
  });
});

test("weekly preview identifies the original commitment after its fixed cutoff moves", async ({
  page,
}) => {
  await boot(page, "today");
  const today = (await requestService(page, "state", { route: "today" })).today;
  const date = new Date(Date.parse(today + "T00:00:00Z") + 86400000)
    .toISOString()
    .slice(0, 10);
  const input = {
    date,
    start: "09:00",
    end: "10:00",
    mode: "standard",
    reserve: 0,
  };
  const id = await requestService(page, "save", {
    table: "tasks",
    data: {
      title: "Submission",
      status: "todo",
      estimated_minutes: 15,
      fixed: 1,
      due_date: date,
      due_time: "09:30",
    },
  });
  const proposal = await requestService(page, "proposal", input);
  await requestService(page, "accept", { input, proposal });
  await requestService(page, "save", {
    table: "tasks",
    id,
    data: { due_time: "08:30" },
  });
  const rev = (await requestService(page, "health")).revision;
  await page.reload();
  await page.getByText("پیشنهاد روز", { exact: true }).click();
  await page.getByLabel("پیشنهاد هفت روزه").check();
  const times = page.locator('main input[type="time"]');
  await times.nth(0).fill("09:00");
  await times.nth(1).fill("10:00");
  await page.getByText("پیشنهاد", { exact: true }).click();
  await page
    .locator("main details summary")
    .filter({ hasText: "حفظ برنامه" })
    .click();
  const conflict = page
    .locator("main details .danger")
    .filter({ hasText: "Submission" });
  await expect(conflict).toContainText(id);
  await expect(conflict).toContainText("موعد زودتر از پایان کار");
  expect((await requestService(page, "health")).revision).toBe(rev);
});

test("dashboard keeps the weekly comparison, assessment, outputs and roadmap on the same version", async ({
  page,
}) => {
  await boot(page, "dashboard");
  await requestService(page, "settings", { timezone: "UTC", locale: "fa" });
  const today = (await requestService(page, "state", { route: "dashboard" }))
    .today;
  const date = (n: number) =>
    new Date(Date.parse(today + "T00:00:00Z") + n * 86400000)
      .toISOString()
      .slice(0, 10);
  const start = today.slice(0, 4) + "-01-01";
  const doc = {
    schema_version: 1,
    kind: "axiom.plan",
    plan: {
      title: "Annual scope",
      start_date: start,
      end_date: today.slice(0, 4) + "-12-31",
      status: "draft",
    },
    areas: [
      { key: "a", title: "Area A", allocation_bp: 6000 },
      { key: "b", title: "Area B", allocation_bp: 4000 },
    ],
    goals: [
      { key: "one", area_key: "a", title: "Other goal" },
      { key: "two", area_key: "b", title: "Selected goal" },
    ],
    seasons: [],
    milestones: [],
    knowledge_nodes: [],
    knowledge_edges: [],
    resources: [],
    capacity_profiles: [],
    calendar_events: [],
    task_templates: [],
  };
  await requestService(page, "draft", { doc });
  const version = await requestService(page, "publish");
  const save = (table: string, data: object) =>
    requestService(page, "save", { table, data });
  const data = await requestService(page, "dashboard");
  const [a, b] = ["Area A", "Area B"].map(
    (title) => data.areas.find((x: any) => x.title === title).id,
  );
  const area = page.locator(".widgets article").filter({ hasText: "Area A" });
  await page.reload();
  await expect(area).toContainText("سهم هدف 60%");
  await expect(area).toContainText("سهم ثبت‌شده —");
  const node_id = await save("knowledge_nodes", {
    title: "Concept A",
    area_id: a,
  });
  await save("knowledge_nodes", { title: "Unmeasured", area_id: a });
  const assessment_id = await save("assessments", {
    title: "Exam",
    node_id,
    type: "exam",
    assessed_date: date(-1),
    source: "paper",
    rubric: "proof",
    result: "pass",
  });
  await save("mastery_evidence", {
    node_id,
    assessment_id,
    verified: 1,
    claimed_level: 3,
    effective_date: date(-1),
    evidence_kind: "assessment",
    notes: "proof",
  });
  for (const [i, area_id] of [a, b, b].entries())
    await save("study_sessions", {
      title: "Practice",
      area_id,
      node_id: i === 0 ? node_id : null,
      local_date: date([-1, -2, -10][i]),
      start: "10:00",
      duration_seconds: i === 0 ? 1800 : 600,
      outcome: "Exercise",
    });
  await save("review_items", { node_id, due_date: today });
  await save("calendar_events", {
    title: "Upcoming appointment",
    kind: "exam",
    timezone: "UTC",
    start_date: date(1),
    all_day: 1,
  });
  await save("allocation_exceptions", {
    title: "Temporary",
    reason: "Exam",
    start_date: date(-6),
    end_date: today,
    shares_json: JSON.stringify({ [a]: 8000, [b]: 2000 }),
  });
  const goal_id = (
    await requestService(page, "state", { route: "goals" })
  ).strategy.scores.find((x: any) => x.goal.title === "Selected goal").goal.id;
  await save("visions", {
    title: "Linked milestone",
    goal_id,
    horizon_start: today,
    status: "confirmed",
  });
  const revision = (await requestService(page, "health")).revision;
  await page.reload();
  for (const text of [
    "پوشش 1/2",
    "دارای شاهد 1/2",
    "30′",
    "سهم هدف 60%",
    "موقت 80%",
    "سهم ثبت‌شده 75.0%",
  ])
    await expect(area).toContainText(text);
  for (const text of ["Upcoming appointment", "1 مرور موعددار", "2 خروجی"])
    await expect(page.locator(".widgets")).toContainText(text);
  await page.getByRole("button", { name: "۳۰ روز", exact: true }).click();
  await expect(area).toContainText("سهم ثبت‌شده 60.0%");
  await expect(page.locator(".widgets")).toContainText("3 خروجی");
  await page.locator('a[href="#/roadmap"]').click();
  await page.getByRole("button", { name: /Linked milestone ·/ }).click();
  await page.getByRole("button", { name: "نمایش هدف مرتبط" }).click();
  const linked = page.locator('article[aria-current="true"]');
  await expect(linked).toContainText("Selected goal");
  await expect(linked).toBeFocused();
  await page.reload();
  await expect(linked).toBeFocused();
  await expect(linked).toHaveAttribute("id", "score-" + goal_id);
  expect((await requestService(page, "dashboard")).navigation.version).toBe(
    version,
  );
  expect((await requestService(page, "health")).revision).toBe(revision);
});

test("experiment comparison separates project and dataset, preserves zero, missing results and linked artifacts", async ({
  page,
}) => {
  await boot(page, "projects");
  const save = (table: string, data: object) =>
    requestService(page, "save", { table, data });
  const project = await save("projects", {
    title: "Study A",
    status: "draft",
    project_type: "research",
  });
  const other = await save("projects", {
    title: "Study B",
    status: "draft",
    project_type: "research",
  });
  const resource_id = await save("resources", {
    title: "Trace notebook",
    kind: "file",
  });
  for (const [i, title] of [
    "Zero run",
    "Negative run",
    "External",
    "Control",
    "Qualitative",
  ].entries()) {
    const experiment_id = await save("experiments", {
      title,
      project_id: i === 2 ? other : project,
      dataset_ref: i === 3 ? "Data B" : "Data A",
      model_version: "algorithm-" + i,
      baseline_ref: "comparison-" + i,
      hardware: "test device",
      parameters_json: JSON.stringify({ step: i }),
      seed: i,
      notes: "replication-" + i,
    });
    await save("experiment_results", {
      experiment_id,
      observed_date: "2025-01-02",
      outcome: "negative",
      metric_name: "error",
      value: i === 4 ? null : -i,
      unit: "m",
      notes: "lesson-" + i,
      next_action: "retry-" + i,
      evidence_ref: "log-" + i,
      resource_id,
    });
  }
  const rev = (await requestService(page, "health")).revision;
  await page.reload();
  await page.getByRole("button", { name: "نتایج", exact: true }).click();
  const chart = page.locator("main section").filter({
    has: page.locator("h3").filter({ hasText: "Study A · Data A · error" }),
  });
  await expect(chart.getByRole("progressbar")).toHaveCount(2);
  await expect(chart).not.toContainText("Control");
  await expect(chart).not.toContainText("External");
  const choose = (name: string) =>
    page
      .locator("main article")
      .filter({ hasText: name })
      .getByRole("button", { name: "مقایسه", exact: true })
      .click();
  await choose("Zero run");
  await choose("Negative run");
  const table = page.locator(".experiment-comparison");
  for (const text of [
    "algorithm-0",
    "comparison-1",
    "test device",
    '"step":1',
    "replication-0",
    "lesson-1",
    "retry-0",
    "log-1",
    "Trace notebook",
    resource_id,
  ])
    await expect(table).toContainText(text);
  await expect(chart.getByRole("progressbar")).toHaveCount(2);
  await expect(
    chart
      .locator("h3 + table tbody tr")
      .filter({ hasText: "Zero run" })
      .locator("td")
      .first(),
  ).toHaveText("0");
  await expect(
    chart
      .locator("h3 + table tbody tr")
      .filter({ hasText: "Negative run" })
      .locator("td")
      .first(),
  ).toHaveText("-1");
  await choose("External");
  await expect(page.locator("main progress")).toHaveCount(0);
  await expect(table).toContainText("Study B");
  await choose("External");
  await choose("Control");
  await expect(page.locator("main progress")).toHaveCount(0);
  await choose("Control");
  await choose("Qualitative");
  await expect(table).toContainText("log-4");
  await expect(table).toContainText("—");
  await expect(page.locator("main progress")).toHaveCount(0);
  await page.getByRole("button", { name: "پاک کردن انتخاب" }).click();
  await expect(table).toHaveCount(0);
  expect((await requestService(page, "health")).revision).toBe(rev);
});

test("two linked results can be compared across pages without copying experiment metadata", async ({
  page,
}) => {
  await boot(page, "projects");
  const project_id = await requestService(page, "save", {
    table: "projects",
    data: { title: "Series", status: "draft", project_type: "research" },
  });
  for (let i = 0; i < 101; i++) {
    const experiment_id = await requestService(page, "save", {
      table: "experiments",
      data: {
        project_id,
        title: "Session " + i,
        dataset_ref: "A",
        baseline_ref: "model-" + i,
      },
    });
    await requestService(page, "save", {
      table: "experiment_results",
      data: {
        experiment_id,
        observed_date: "2026-01-01",
        metric_name: "distance",
        value: i,
        unit: "m",
        outcome: "inconclusive",
      },
    });
  }
  const first = (
    await requestService(page, "list", { table: "experiment_results" })
  ).items[0];
  const last = (
    await requestService(page, "list", {
      table: "experiment_results",
      offset: 100,
    })
  ).items[0];
  const rev = (await requestService(page, "health")).revision;
  await page.reload();
  await page.getByRole("button", { name: "نتایج", exact: true }).click();
  const compare = page.getByRole("button", { name: "مقایسه", exact: true });
  await expect(compare).toHaveCount(100);
  await compare.first().click();
  await page.getByRole("button", { name: "بعدی", exact: true }).click();
  await expect(compare).toHaveCount(1);
  await compare.click();
  const table = page.locator(".experiment-comparison");
  for (const r of [first, last]) {
    await expect(table).toContainText(r.id);
    await expect(table).toContainText(r.experiment_id);
    await expect(table).toContainText("model-" + r.value);
  }
  await expect(page.locator("main progress")).toHaveCount(2);
  expect((await requestService(page, "health")).revision).toBe(rev);
});

test("daily task editor retains a parent, first step, linked resource, prerequisite and series", async ({
  page,
}) => {
  await boot(page, "today");
  await requestService(page, "settings", {
    locale: "en",
    calendar: "gregory",
    timezone: "UTC",
  });
  const save = (table: string, data: object) =>
    requestService(page, "save", { table, data });
  const parent = await save("tasks", { title: "Parent", status: "todo" });
  const prior = await save("tasks", { title: "Before", status: "todo" });
  const resource = await save("resources", {
    title: "Worksheet",
    kind: "book",
  });
  const today = (await requestService(page, "state", { route: "today" })).today;
  await page.reload();
  const dialog = page.getByRole("dialog");
  const submit = async () => {
    await dialog.getByRole("button", { name: "Save", exact: true }).click();
    await expect(dialog).toHaveCount(0);
    await expect(page.locator("main")).toHaveAttribute("aria-busy", "false");
  };
  const add = () =>
    page.getByRole("button", { name: "Add", exact: true }).first().click();
  await add();
  await dialog.getByLabel(/^Title/).fill("Child");
  await dialog.getByLabel(/^Parent task id/).selectOption(parent);
  await dialog.getByLabel(/^Resource id/).selectOption(resource);
  await dialog.getByLabel(/^Next action/).fill("Open the exercise");
  await dialog.getByLabel(/^Estimated minutes/).fill("20");
  await dialog.getByLabel(/^Priority/).selectOption("high");
  await dialog.getByLabel(/^Status/).selectOption("todo");
  await dialog.getByLabel(/^Due date/).fill(today);
  await submit();
  const tasks = async () =>
    (await requestService(page, "list", { table: "tasks" })).items;
  const child = (await tasks()).find((r: any) => r.title === "Child");
  expect(child).toMatchObject({
    parent_task_id: parent,
    resource_id: resource,
    next_action: "Open the exercise",
    estimated_minutes: 20,
    priority: "high",
    due_date: today,
  });
  await page
    .getByRole("button", { name: "Task dependencies", exact: true })
    .click();
  await add();
  await dialog.getByLabel(/^Prerequisite task id/).selectOption(prior);
  await dialog.getByLabel(/^Dependent task id/).selectOption(child.id);
  await submit();
  await page
    .getByRole("button", { name: "Recurrence rules", exact: true })
    .click();
  await add();
  await dialog.getByLabel(/^Title/).fill("Daily work");
  await dialog.getByLabel(/^Task id/).selectOption(child.id);
  await dialog.getByLabel(/^Frequency/).selectOption("daily");
  await dialog.getByLabel(/^Start date/).fill(today);
  await submit();
  const make = page.getByRole("button", {
    name: "Create today’s occurrence",
    exact: true,
  });
  await make.click();
  await expect.poll(async () => (await tasks()).length).toBe(4);
  await make.click();
  await expect(page.locator("main")).toHaveAttribute("aria-busy", "false");
  await page.reload();
  const rows = await tasks();
  expect(rows).toHaveLength(4);
  expect(rows.find((r: any) => r.occurrence_key)).toMatchObject({
    resource_id: resource,
    estimated_minutes: 20,
    due_date: today,
  });
  expect(
    (await requestService(page, "list", { table: "task_dependencies" })).items,
  ).toEqual(
    expect.arrayContaining([
      expect.objectContaining({
        prerequisite_task_id: prior,
        dependent_task_id: child.id,
      }),
    ]),
  );
  expect(
    (await requestService(page, "list", { table: "recurrence_rules" })).items[0]
      .task_id,
  ).toBe(child.id);
  expect(rows.find((r: any) => r.id === child.id).goal_id).toBeNull();
});

test("language templates, independent skill goals, sample filtering and a deferred third track", async ({
  page,
}) => {
  await boot(page, "languages");
  await requestService(page, "settings", {
    locale: "en",
    calendar: "gregory",
    timezone: "UTC",
  });
  await page.reload();
  const template = page.getByRole("button", {
    name: "Add English and Arabic template",
  });
  await template.click();
  await expect(template).toHaveCount(0);
  const list = async (table: string) =>
    (await requestService(page, "list", { table })).items;
  const tracks = await list("languages");
  const skills = await list("language_skills");
  const track = (code: string) => tracks.find((r: any) => r.code === code);
  const names = (code: string) =>
    skills
      .filter((s: any) => s.language_id === track(code).id)
      .map((s: any) => s.title)
      .sort();
  expect(names("en")).toEqual(
    [
      "Reading",
      "Listening",
      "Speaking",
      "Writing",
      "Scientific reading",
      "Vocabulary",
    ].sort(),
  );
  expect(names("ar")).toEqual(
    [
      "صرف",
      "نحو",
      "جذر",
      "فهم النص",
      "قرآني وكلاسيكي",
      "فصحى",
      "استماع",
      "محادثة",
    ].sort(),
  );
  expect(tracks.every((r: any) => r.active === 1)).toBe(true);
  const dialog = page.getByRole("dialog");
  const save = async () => {
    await dialog.getByRole("button", { name: "Save", exact: true }).click();
    await expect(dialog).toHaveCount(0);
  };
  for (const [name, target, sample] of [
    ["Reading", "Paper summaries", "English reading sample"],
    ["صرف", "Analyse patterns", "تحليل المثال"],
  ]) {
    const row = page
      .locator("main article")
      .filter({ has: page.getByText(name, { exact: true }) });
    await row.getByRole("button", { name: "Edit", exact: true }).click();
    await dialog.getByLabel("Target").fill(target);
    await dialog.getByLabel("Sample").fill(sample);
    await save();
    await expect(row).toContainText(sample);
  }
  await page.getByRole("button", { name: "Add", exact: true }).first().click();
  await dialog.getByLabel(/^Title/).fill("Additional track");
  await dialog.getByLabel(/^Code/).fill("fr");
  await dialog.getByLabel(/^Active/).uncheck();
  await save();
  await page.reload();
  await expect(page.getByText(/Additional track · Deferred/)).toBeVisible();
  const search = page.getByRole("searchbox", { name: "Filter" });
  await search.fill("تحليل المثال");
  await expect(
    page.locator("main article strong").filter({ hasText: "صرف" }),
  ).toHaveCount(1);
  await expect(
    page.locator("main article").filter({ hasText: "Analyse patterns" }),
  ).toHaveCount(1);
  await expect(
    page.locator("main article").filter({ hasText: "Paper summaries" }),
  ).toHaveCount(0);
  await search.fill("");
  expect(
    (await list("language_skills")).filter((x: any) => x.target),
  ).toHaveLength(2);
  expect(
    (await list("language_skills")).every((x: any) => !x.self_reported_level),
  ).toBe(true);
  expect(await list("assessments")).toHaveLength(0);
  expect(await list("plan_versions")).toHaveLength(0);
});

test("coverage orders chapters by curriculum sequence while only the course near its exam receives a warning", async ({
  page,
}) => {
  await boot(page, "study");
  await requestService(page, "settings", {
    timezone: "UTC",
    locale: "en",
    confirmed_courses: "alpha، beta",
    exam_days: 10,
  });
  const today = (await requestService(page, "state", { route: "study" })).today;
  const date = (offset: number) =>
    new Date(Date.parse(today + "T00:00Z") + offset * 86400000)
      .toISOString()
      .slice(0, 10);
  const save = (table: string, data: object) =>
    requestService(page, "save", { table, data });
  for (const course of ["alpha", "beta"]) {
    const area_id = await save("life_areas", { title: course });
    await save("calendar_events", {
      title: course + " exam",
      area_id,
      start_date: date(course === "alpha" ? 9 : 22),
      all_day: 1,
      timezone: "UTC",
      kind: "exam",
    });
    for (const [i, chapter] of ["10", "2", "1"].entries()) {
      const node_id = await save("knowledge_nodes", {
        title: course + " " + chapter,
        course_scope_key: course,
        area_id,
        chapter,
        sort_order: i + 1,
      });
      if (course === "alpha" && chapter === "10") {
        for (const d of [-1, -2])
          await save("study_sessions", {
            node_id,
            area_id,
            local_date: date(d),
            start: "12:00",
            duration_seconds: 600,
            outcome: "practice",
            title: "Practice",
          });
      }
      if (course === "beta" && chapter === "2") {
        const assessment_id = await save("assessments", {
          node_id,
          title: "Paper",
          type: "exam",
          assessed_date: date(-1),
          rubric: "proof",
          source: "paper",
          result: "pass",
        });
        await save("mastery_evidence", {
          node_id,
          assessment_id,
          verified: 1,
          claimed_level: 4,
          effective_date: date(-1),
          evidence_kind: "assessment",
          notes: "checked proof",
        });
      }
    }
  }
  const rev = (await requestService(page, "health")).revision;
  await page.reload();
  const coverage = page.locator("main section").filter({
    has: page.getByRole("heading", { name: "Provisional chapter coverage" }),
  });
  const alpha = coverage.locator("article").filter({ hasText: "alpha · 10" });
  await expect(alpha).toContainText("2 sessions · Mean assessed level —");
  await expect(alpha).toContainText("Later chapters without evidence · 2 · 1");
  await expect(coverage).toContainText(
    "beta · 2 · 0 sessions · Mean assessed level 4.0",
  );
  await expect(coverage).toContainText("alpha / 10 · 1/1 · 0/1 · 0/1");
  await expect(coverage).toContainText("beta / 2 · 0/1 · 1/1 · 1/1");
  await expect(coverage).toContainText("alpha exam · " + date(9) + " · 2/3");
  await expect(coverage).not.toContainText("beta exam");
  expect((await requestService(page, "health")).revision).toBe(rev);
});

test("project stage skips and reversals require reasons and retain budget and milestone after archiving", async ({
  page,
}) => {
  await boot(page, "projects");
  await requestService(page, "settings", { locale: "en", timezone: "UTC" });
  await page.reload();
  await page.getByRole("button", { name: "Add", exact: true }).first().click();
  const dialog = page.getByRole("dialog");
  const submit = async () => {
    await dialog.getByRole("button", { name: "Save", exact: true }).click();
    await expect(dialog).toHaveCount(0);
  };
  await dialog.getByLabel(/^Title/).fill("Study delta");
  await dialog.getByLabel(/^Project type/).selectOption("research");
  await dialog.getByLabel(/^Status/).selectOption("active");
  await dialog.getByLabel(/^Workflow stage/).selectOption("literature");
  await dialog.getByLabel(/^Problem/).fill("Stability");
  await dialog.getByLabel(/^Why/).fill("Reproducibility");
  await dialog.getByLabel(/^Scope/).fill("Reference implementation");
  await dialog.getByLabel(/^Outputs/).fill("Comparison");
  await dialog.getByLabel(/^Success criteria/).fill("Independent replication");
  await dialog.getByLabel(/^Hypothesis/).fill("Stable under reordering");
  await dialog.getByLabel(/^Milestone/).fill("Replication report");
  await dialog.getByLabel(/^Budget minutes/).fill("140");
  await dialog.getByLabel(/^Next action/).fill("Compare papers");
  await submit();
  const row = page.locator("main article").filter({ hasText: "Study delta" });
  await expect(row).toContainText("Compare papers");
  const project = async () =>
    (await requestService(page, "list", { table: "projects" })).items[0];
  const id = (await project()).id;
  const concurrent = {
    title: "Additional",
    status: "active",
    project_type: "research",
    next_action: "Read",
  };
  await expect(
    requestService(page, "save", { table: "projects", data: concurrent }),
  ).rejects.toThrow(/PROJECT_CAP/);
  for (const [stage, reason] of [
    ["experiment", "Earlier pilot completed"],
    ["model", "Revisit assumptions"],
  ]) {
    const rev = (await requestService(page, "health")).revision;
    await expect(
      requestService(page, "save", {
        table: "projects",
        id,
        data: { workflow_stage: stage, reason: null },
      }),
    ).rejects.toThrow(/REASON/);
    expect((await requestService(page, "health")).revision).toBe(rev);
    await row.getByRole("button", { name: "Edit", exact: true }).click();
    await dialog.getByLabel(/^Workflow stage/).selectOption(stage);
    await dialog.getByLabel(/^Reason/).fill(reason);
    await submit();
    expect(await project()).toMatchObject({
      id,
      workflow_stage: stage,
      reason,
    });
  }
  for (const stage of [
    "baseline",
    "prototype",
    "experiment",
    "analysis",
    "report",
  ]) {
    await row.getByRole("button", { name: "Edit", exact: true }).click();
    await dialog.getByLabel(/^Workflow stage/).selectOption(stage);
    await dialog.getByLabel(/^Reason/).fill("");
    await submit();
    expect((await project()).workflow_stage).toBe(stage);
  }
  for (const status of ["paused", "active", "completed", "archived"]) {
    await row.getByRole("button", { name: "Edit", exact: true }).click();
    await dialog.getByLabel(/^Status/).selectOption(status);
    await submit();
    expect((await project()).status).toBe(status);
  }
  await page.reload();
  await row.getByRole("button", { name: "History", exact: true }).click();
  await expect(row).toContainText("Earlier pilot completed");
  await expect(row).toContainText("Revisit assumptions");
  expect(await project()).toMatchObject({
    id,
    milestone: "Replication report",
    budget_minutes: 140,
    status: "archived",
    workflow_stage: "report",
    problem: "Stability",
    why: "Reproducibility",
    scope: "Reference implementation",
    outputs: "Comparison",
    success_criteria: "Independent replication",
    hypothesis: "Stable under reordering",
  });
  await requestService(page, "save", {
    table: "projects",
    id,
    data: { status: "active" },
  });
  await requestService(page, "save", {
    table: "projects",
    data: { ...concurrent, project_type: "university" },
  });
  await expect(
    requestService(page, "save", { table: "projects", data: concurrent }),
  ).rejects.toThrow(/PROJECT_CAP/);
  await requestService(page, "save", {
    table: "projects",
    data: concurrent,
    override: true,
  });
  expect(
    (await requestService(page, "list", { table: "projects" })).items.filter(
      (p: any) => p.status === "active",
    ),
  ).toHaveLength(3);
});

test("QA5 calendar grids and recurring ICS exchange preserve moved and skipped dates", async ({
  page,
}) => {
  await boot(page, "calendar");
  const prefs = {
    locale: "en",
    calendar: "gregory",
    week_start: 1,
    timezone: "UTC",
  };
  await requestService(page, "settings", prefs);
  await page.reload();
  const date = page.locator('main input[type="date"]').first();
  await date.fill("2027-01-04");
  await page.getByRole("button", { name: "Month", exact: true }).click();
  const grid = page.locator("main .month");
  await expect(grid.locator("article")).toHaveCount(35);
  const data = [
    "BEGIN:VCALENDAR",
    "BEGIN:VEVENT",
    "UID:qa5",
    "SUMMARY:Seminar",
    "DTSTART:20270104T090000Z",
    "DTEND:20270104T100000Z",
    "RRULE:FREQ=WEEKLY",
    "EXDATE:20270111T090000Z",
    "END:VEVENT",
    "END:VCALENDAR",
  ].join("\r\n");
  const upload = async (buffer: Buffer) => {
    await page.locator('input[accept=".ics"]').setInputFiles({
      name: "calendar.ics",
      mimeType: "text/calendar",
      buffer,
    });
    await page.getByRole("button", { name: "Confirm import" }).click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
  };
  await upload(Buffer.from(data));
  await expect(grid.getByText(/Seminar/)).toHaveCount(3);
  const range = { from: "2027-01-01", to: "2027-01-31" };
  const initial = await requestService(page, "calendar", range);
  await requestService(page, "series_change", {
    action: "move",
    id: initial[0].rule_id,
    date: "2027-01-18",
    replacement_date: "2027-01-19",
    start: "12:00",
    end: "13:00",
  });
  await page.reload();
  await date.fill("2027-01-19");
  const saved = page.waitForEvent("download");
  await page.getByRole("button", { name: "ICS ↓", exact: true }).click();
  const file = await saved;
  const { readFile } = await import("node:fs/promises");
  const output = await readFile(await file.path());
  expect(output.toString()).toContain("RECURRENCE-ID:20270118T090000Z");
  await upload(output);
  const after = await requestService(page, "calendar", range);
  expect(after).toHaveLength(3);
  expect(after[1].start_at_ms).toBe(Date.parse("2027-01-19T12:00Z"));
  await requestService(page, "settings", {
    ...prefs,
    calendar: "persian",
    week_start: 6,
  });
  await page.reload();
  await date.fill("2025-03-21");
  await page.getByRole("button", { name: "Month", exact: true }).click();
  await expect(grid.locator("article")).toHaveCount(42);
});

test("QA51 populated keyboard order and stale strategic preview", async ({
  page,
}) => {
  await boot(page, "goals");
  await page.getByText("ذخیره پیش‌نویس", { exact: true }).waitFor();
  await requestService(page, "settings", { timezone: "UTC", locale: "en" });
  const doc = {
    kind: "axiom.plan",
    schema_version: 1,
    plan: {
      title: "Synthetic",
      start_date: "2027-01-01",
      end_date: "2027-12-31",
      status: "draft",
    },
    areas: [{ key: "math", title: "Math", allocation_bp: 10000 }],
    goals: Array.from({ length: 48 }, (_, i) => ({
      key: "g" + i,
      title: "Goal " + i,
      area_key: "math",
      parent_key: i > 1 ? "g" + (i - 1) : null,
      weight: 2,
    })),
    knowledge_nodes: [],
    knowledge_edges: [],
    milestones: [],
    resources: [],
    calendar_events: [],
    capacity_profiles: [],
    task_templates: [
      {
        key: "t",
        title: "Assignment",
        estimated_minutes: 40,
        goal_key: "g47",
        area_key: "math",
      },
    ],
  };
  await requestService(page, "draft", { doc });
  await page.reload();
  await page
    .locator("main button")
    .filter({ hasText: /^goals$/i })
    .first()
    .click();
  const outline = page.getByLabel(/Goal tree/);
  await expect(outline.locator("option")).toHaveCount(48);
  await outline.selectOption("g1");
  await outline.press("Alt+ArrowUp");
  await expect(outline.locator("option").first()).toHaveAttribute(
    "value",
    "g1",
  );
  await page.getByText("Drag goals to rearrange").click();
  await page.getByLabel("Drop onto another goal to change parent").check();
  await page
    .getByRole("button", { name: "Goal 4", exact: true })
    .dragTo(page.getByRole("button", { name: "Goal 1", exact: true }));
  await page.getByText("Save draft", { exact: true }).click();
  await expect
    .poll(
      async () =>
        (await requestService(page, "state", { route: "goals" })).strategy.draft
          .goals[0].key,
    )
    .toBe("g1");
  const saved = (await requestService(page, "state", { route: "goals" }))
    .strategy.draft.goals;
  expect(saved.find((r: { key: string }) => r.key === "g4")).toMatchObject({
    parent_key: "g1",
    weight: 2,
  });
  await requestService(page, "publish");
  doc.goals[47].title = "Adjusted";
  await requestService(page, "draft", { doc });
  await requestService(page, "request_change", {
    reason: "Updated goal",
    impact: "One task",
  });
  const tasks = await requestService(page, "list", { table: "tasks" });
  await requestService(page, "change_tasks", {
    ids: [tasks.items[0].id],
    action: "partial",
    minutes: 10,
  });
  await page.reload();
  await expect(page.getByText(/Inputs changed/)).toBeVisible();
  await expect(page.getByText("Compare for a new request")).toBeVisible();
  await page.getByText("Impact on plans and tasks").click();
  await expect(
    page
      .locator("details[open] pre")
      .filter({ hasText: "open_tasks_on_changed_goals" }),
  ).toContainText("g47");
});

test("QA51 recurring resize crosses midnight and persists through the exception editor", async ({
  page,
}) => {
  await boot(page, "calendar");
  await requestService(page, "settings", {
    locale: "en",
    calendar: "gregory",
    timezone: "UTC",
  });
  const event_id = await requestService(page, "save", {
    table: "calendar_events",
    data: {
      title: "Late class",
      timezone: "UTC",
      start_date: "2027-01-04",
      start: "23:00",
      end: "23:45",
      fixed: 1,
    },
  });
  await requestService(page, "save", {
    table: "recurrence_rules",
    data: {
      title: "Late class",
      event_id,
      start_date: "2027-01-04",
      frequency: "weekly",
    },
  });
  await page.reload();
  await page.locator('main input[type="date"]').first().fill("2027-01-04");
  const handle = page.getByTitle("Drag to resize end").first();
  await handle.scrollIntoViewIfNeeded();
  const box = (await handle.boundingBox())!;
  await page.mouse.move(box.x + 5, box.y + 5);
  await page.mouse.down();
  await page.mouse.move(box.x + 5, box.y + 29, { steps: 4 });
  await page.mouse.up();
  const dialog = page.getByRole("dialog");
  await expect(dialog.locator("input[type=number]")).toHaveValue("1");
  await dialog.getByRole("button", { name: "Save", exact: true }).click();
  await expect(dialog).toHaveCount(0);
  const events = await requestService(page, "calendar", {
    from: "2027-01-04",
    to: "2027-01-12",
  });
  expect(
    events.map(
      (r: { end_at_ms: number; start_at_ms: number }) =>
        (r.end_at_ms - r.start_at_ms) / 60000,
    ),
  ).toEqual([75, 45]);
});

test("QA6 quick finish and all five deferred study checks persist", async ({
  page,
}) => {
  await boot(page, "focus");
  await requestService(page, "settings", {
    locale: "en",
    timezone: "UTC",
    calendar: "gregory",
  });
  await page.reload();
  await page.getByRole("button", { name: "Start focus" }).click();
  const finish = page.getByRole("button", { name: "Finish", exact: true });
  await expect(finish).toBeVisible();
  await page.waitForTimeout(1150);
  const started = Date.now();
  await page.getByLabel("Outcome", { exact: true }).fill("Short lemma");
  await finish.click();
  await expect(finish).toHaveCount(0);
  expect(Date.now() - started).toBeLessThan(10000);
  const row = page
    .locator("main article")
    .filter({ hasText: "Short lemma" })
    .first();
  await row.getByRole("button", { name: "Edit", exact: true }).click();
  const dialog = page.getByRole("dialog");
  const checklist = dialog.locator("fieldset").getByRole("checkbox");
  await expect(checklist).toHaveCount(5);
  for (let i = 0; i < 5; i++) await checklist.nth(i).check();
  await dialog.getByLabel("Next action", { exact: true }).fill("Read chapter");
  await dialog.getByRole("button", { name: "Save", exact: true }).click();
  await expect(dialog).toHaveCount(0);
  await page.reload();
  const list = (await requestService(page, "list", { table: "study_sessions" }))
    .items;
  expect(list).toHaveLength(1);
  expect(list[0]).toMatchObject({
    outcome: "Short lemma",
    checklist: "prerequisite,concept,example,independent,summary",
    next_action: "Read chapter",
    continuation: "continue",
  });
  expect(list[0].duration_seconds).toBeGreaterThan(0);
});
test("QA6 external exam correction cancels only unused remediation", async ({
  page,
}) => {
  await boot(page, "study");
  await requestService(page, "settings", {
    locale: "en",
    timezone: "UTC",
    calendar: "gregory",
  });
  const node = await requestService(page, "save", {
    table: "knowledge_nodes",
    data: { title: "Sets" },
  });
  const id = await requestService(page, "save", {
    table: "assessments",
    data: {
      node_id: node,
      assessed_date: "2025-01-01",
      type: "external",
      title: "Short exam",
      rubric: "Proof",
      raw_score: 2,
      max_score: 10,
      result: "fail",
      source: "Mock paper",
    },
  });
  await page.reload();
  await page.locator(".tabs").getByText("Assessments", { exact: true }).click();
  const row = page
    .locator("main article")
    .filter({ hasText: "Short exam" })
    .first();
  await row.getByText("Files and attachments", { exact: true }).click();
  await expect(row.getByRole("button", { name: "Managed copy" })).toBeVisible();
  await row
    .getByText("Corrective exercise and review", { exact: true })
    .click();
  await row.getByLabel("Corrective step").fill("Rework proof");
  await row
    .getByRole("button", { name: "Create task and keep or schedule review" })
    .click();
  await expect
    .poll(
      async () =>
        (await requestService(page, "list", { table: "tasks" })).items.length,
    )
    .toBe(1);
  await row.getByRole("button", { name: "Edit", exact: true }).click();
  const dialog = page.getByRole("dialog");
  await dialog
    .getByLabel("Assessment correction reason")
    .fill("Transcribed wrong");
  await dialog.getByLabel("Raw score").fill("9");
  await dialog.getByLabel(/^Result/).selectOption("pass");
  await dialog.getByRole("button", { name: "Save", exact: true }).click();
  await expect(dialog).toHaveCount(0);
  expect(
    (await requestService(page, "history", { table: "assessments", id }))[0]
      .reason,
  ).toBe("Transcribed wrong");
  expect(
    (await requestService(page, "list", { table: "tasks" })).items[0].status,
  ).toBe("cancelled");
});
test("QA6 reciprocal CSV reimport keeps the review pair", async ({ page }) => {
  await boot(page, "languages");
  await requestService(page, "settings", {
    locale: "en",
    timezone: "UTC",
    calendar: "gregory",
  });
  await requestService(page, "save", {
    table: "flashcards",
    data: { front: "عَلَم", back: "پرچم · flag", active: 1 },
  });
  await page.reload();
  await page.locator(".tabs").getByText("Flashcards", { exact: true }).click();
  await page.getByRole("button", { name: "Schedule reverse card" }).click();
  await expect(page.getByText("Reverse card scheduled")).toBeVisible();
  const download = page.waitForEvent("download");
  await page.getByRole("button", { name: /Export all cards/ }).click();
  await page
    .locator('input[accept=".csv"]')
    .setInputFiles(await (await download).path());
  await expect(page.getByText(/Duplicate rows 1, 2/)).toBeVisible();
  await page.getByRole("button", { name: "Confirm import" }).click();
  await expect(page.getByText(/Inserted 0/)).toBeVisible();
  expect(
    (await requestService(page, "list", { table: "review_items" })).items,
  ).toHaveLength(2);
});
test("QA6 project failure form schedules the next step and exports research", async ({
  page,
}) => {
  await boot(page, "projects");
  await requestService(page, "settings", {
    locale: "en",
    timezone: "UTC",
    calendar: "gregory",
  });
  const project = await requestService(page, "save", {
    table: "projects",
    data: {
      title: "Theory",
      status: "active",
      project_type: "research",
      commit_ref: "cafe123",
    },
  });
  await requestService(page, "save", {
    table: "experiments",
    data: { title: "Trial", project_id: project },
  });
  await page.reload();
  await page.locator(".tabs").getByText("Experiments", { exact: true }).click();
  await page.getByText("Document failed experiment").click();
  for (const [field, value] of [
    ["What was the hypothesis?", "Lower loss"],
    ["What experiment was performed?", "Baseline"],
    ["What was learned?", "Underfit"],
    ["Metric name", "Error"],
    ["Unit", "%"],
    ["What is the next action?", "Repeat trial"],
  ])
    await page.getByLabel(field).fill(value);
  await page.getByLabel("Create task for active project").check();
  await page
    .locator("form")
    .getByRole("button", { name: "Save", exact: true })
    .click();
  await expect(page.getByText("Result recorded")).toBeVisible();
  await page.locator(".tabs").getByText("Projects", { exact: true }).click();
  await expect(page.getByText(/Actionable · Repeat trial/)).toBeVisible();
  const fs = await import("node:fs/promises");
  for (const format of ["Markdown", "CSV"]) {
    const download = page.waitForEvent("download");
    await page
      .getByRole("button", { name: new RegExp("Research report · " + format) })
      .click();
    const report = await fs.readFile(await (await download).path(), "utf8");
    for (const expected of ["Underfit", "Repeat trial", "cafe123"])
      expect(report).toContain(expected);
  }
});
test("QA6 group editions and explicitly merge a duplicate", async ({
  page,
}) => {
  await boot(page, "resources");
  await requestService(page, "settings", { locale: "en", timezone: "UTC" });
  for (const edition of ["original", "extra copy"]) {
    await requestService(page, "save", {
      table: "resources",
      data: {
        kind: "paper",
        title: "Synthetic publication",
        edition,
        doi: "10.001/fixture",
      },
    });
  }
  await page.reload();
  await page.getByLabel("Title, author, tag or identifier").fill("10.001");
  await expect(page.getByText(/Possible duplicate/)).toHaveCount(2);
  page.once("dialog", (d) => d.accept("Verified same edition"));
  await page.getByRole("button", { name: "Merge into first" }).first().click();
  await expect
    .poll(
      async () =>
        (await requestService(page, "list", { table: "resources" })).items
          .length,
    )
    .toBe(1);
  await page.reload();
  await expect(
    page.getByRole("button", { name: /Synthetic publication · / }),
  ).toHaveCount(1);
  await expect(page.getByText(/Possible duplicate/)).toHaveCount(0);
});
test("QA7 weekly draft, confirmation and correction retain one follow-up", async ({
  page,
}) => {
  await boot(page, "reviews");
  const action = page.getByLabel("گام بعد", { exact: true }).first();
  await action.fill("حل تمرین");
  await page.getByRole("button", { name: "ذخیرهٔ پیش‌نویس" }).click();
  await expect(
    page.getByRole("button", { name: /ادامهٔ پیش‌نویس/ }),
  ).toBeVisible();
  await page.reload();
  await page.getByRole("button", { name: /ادامهٔ پیش‌نویس/ }).click();
  await expect(action).toHaveValue("حل تمرین");
  const preview = page
    .getByRole("button", { name: "پیش‌نمایش", exact: true })
    .first();
  const save = page.getByRole("button", { name: "ثبت نسخه", exact: true });
  await preview.click();
  await page.getByLabel(/ایجاد کار پیگیری/).check();
  await save.click();
  await page.getByRole("button", { name: "اصلاح در نسخهٔ تازه" }).click();
  await page.getByLabel("تصمیم‌ها", { exact: true }).first().fill("تغییر");
  await preview.click();
  await save.click();
  await expect(page.getByRole("button", { name: /نسخه چاپی/ })).toHaveCount(2);
  expect(
    (await requestService(page, "list", { table: "tasks" })).items,
  ).toHaveLength(1);
});
test("QA7 private journal search, settings and Unicode export", async ({
  page,
}) => {
  await boot(page, "journal");
  await requestService(page, "settings", {
    locale: "en",
    timezone: "UTC",
    calendar: "gregory",
    journal_energy: 1,
    journal_mood: 0,
    journal_search: 0,
  });
  const text = "كِتاب ۱۲ عَرَبِيّ Private";
  await requestService(page, "save", {
    table: "journal_entries",
    data: {
      title: text,
      body_md: "**یادداشت**",
      energy: "0",
      local_date: "2026-01-02",
      entry_kind: "independent",
    },
  });
  await page.reload();
  await page.getByLabel("Search private entries").fill("کتاب 12");
  const file = page.waitForEvent("download");
  await page.getByRole("button", { name: /Export matching entries/ }).click();
  const fs = await import("node:fs/promises");
  const entries = JSON.parse(
    await fs.readFile(await (await file).path(), "utf8"),
  );
  expect(entries[0].title).toBe(text);
  await page.getByRole("button", { name: /2026-01-02 ·/ }).click();
  const modal = page.getByRole("dialog");
  await expect(modal.getByLabel("Energy")).toHaveValue("0");
  await expect(modal.getByLabel("Mood")).toHaveCount(0);
  expect(await requestService(page, "search", { q: "کتاب" })).toEqual([]);
});
test("QA7 filtered report table and CSV use one recorded source", async ({
  page,
}) => {
  await boot(page, "analytics");
  await requestService(page, "settings", {
    locale: "en",
    timezone: "UTC",
    calendar: "gregory",
  });
  const today = (await requestService(page, "state", { route: "analytics" }))
    .today;
  const area = await requestService(page, "save", {
    table: "life_areas",
    data: { title: "جبر عَرَبِيّ" },
  });
  for (const [i, id] of [area, null].entries())
    await requestService(page, "save", {
      table: "study_sessions",
      data: {
        local_date: today,
        title: "Proof",
        area_id: id,
        start: "0" + i + ":00",
        duration_seconds: 300,
      },
    });
  await page.reload();
  await page.locator("main select").first().selectOption(area);
  await page.getByRole("button", { name: "Calculate", exact: true }).click();
  await expect(
    page.locator("main p").filter({ hasText: area }).first(),
  ).toBeVisible();
  await expect(
    page.getByRole("table", { name: /Duration by area/ }),
  ).toContainText("300");
  const file = page.waitForEvent("download");
  await page.getByRole("button", { name: /All report fields/ }).click();
  const fs = await import("node:fs/promises");
  const csv = await fs.readFile(await (await file).path(), "utf8");
  const rows = (await import("papaparse")).default.parse<
    Record<string, string>
  >(csv, { header: true }).data;
  expect(rows.find((r) => r.path === "totals.actual_seconds")).toMatchObject({
    value: "300",
    unit: "s",
    area_filter: area,
  });
  expect(rows.filter((r) => r.path.match(/^activity\.\d+\.id$/))).toHaveLength(
    1,
  );
});
test("QA7 manual return preserves the checkpoint and starts focus", async ({
  page,
}) => {
  await boot(page, "recovery");
  await requestService(page, "settings", {
    locale: "en",
    timezone: "UTC",
    calendar: "gregory",
  });
  const today = (await requestService(page, "state", { route: "recovery" }))
    .today;
  await requestService(page, "save", {
    table: "study_sessions",
    data: {
      local_date: "2025-01-01",
      title: "Interrupted",
      bookmark: "Chapter nine",
      start: "11:00",
      duration_seconds: 450,
      continuation: "paused",
    },
  });
  await requestService(page, "save", {
    table: "interruptions",
    data: { reason: "Vacation", status: "pause", start_date: today },
  });
  await page.reload();
  await expect(page.getByText(/Chapter nine/).first()).toBeVisible();
  await page.getByRole("button", { name: "Return today" }).click();
  await page
    .getByRole("button", { name: "Continue from last checkpoint" })
    .click();
  await expect(page).toHaveURL(/#\/focus/);
  const rows = (await requestService(page, "list", { table: "study_sessions" }))
    .items;
  expect(rows).toHaveLength(1);
  expect(rows[0].bookmark).toBe("Chapter nine");
});

test("QA71 selective settings reset and protected workspace reset", async ({
  page,
}) => {
  await boot(page);
  await requestService(page, "settings", {
    locale: "en",
    timezone: "UTC",
    pomodoro: 48,
    calendar: "gregory",
  });
  await page.reload();
  const timer = page.getByLabel("Pomodoro", { exact: true });
  await expect(timer).toHaveValue("48");
  await page.getByText("Reset preferences", { exact: true }).click();
  await page.getByRole("button", { name: "Reset selected preference" }).click();
  await expect(timer).toHaveValue("25");
  await page.reload();
  await expect(timer).toHaveValue("25");
  await page.getByRole("button", { name: "Reset workspace" }).click();
  await expect(page.getByRole("dialog").getByLabel("Confirmation")).toHaveValue(
    "",
  );
  await page.keyboard.press("Escape");
  await expect(timer).toHaveValue("25");
});
test("QA71 local diagnostic download, offline licenses and private export boundary", async ({
  page,
}) => {
  await boot(page);
  await requestService(page, "settings", { locale: "en", timezone: "UTC" });
  await requestService(page, "save", {
    table: "journal_entries",
    data: { title: "PrivateText", body_md: "عَرَبِيّ", local_date: "2026-12-10" },
  });
  await page.reload();
  const read = async (name: string) => {
    const download = page.waitForEvent("download");
    await page.getByRole("button", { name, exact: true }).click();
    const path = await (await download).path();
    return (await import("node:fs/promises")).readFile(path, "utf8");
  };
  await page.getByRole("button", { name: "Integrity check" }).click();
  const diagnostic = JSON.parse(await read("Diagnostics"));
  expect(Object.keys(diagnostic).sort()).toEqual([
    "app",
    "arch",
    "integrity",
    "os",
    "schema",
    "sqlite",
  ]);
  expect(diagnostic.schema).toBe(9);
  await page.getByText("Export records", { exact: true }).click();
  const records = await read("Save export");
  expect(records).not.toContain("PrivateText");
  expect(JSON.parse(records).journal_included).toBe(false);
  await page.getByText("Third-party notices", { exact: true }).click();
  await page.getByRole("button", { name: "Full license texts" }).click();
  await expect(page.locator("details[open] pre").last()).toContainText(
    "Mozilla Public License",
  );
});
test("QA71 demo switch, return and independent removal", async ({ page }) => {
  await boot(page);
  await requestService(page, "settings", { locale: "en", timezone: "UTC" });
  await page.reload();
  await Promise.all([
    page.waitForEvent("load"),
    page.getByRole("button", { name: "Open isolated demo" }).click(),
  ]);
  await Promise.all([
    page.waitForEvent("load"),
    page.getByRole("button", { name: "بازگشت به محیط اصلی" }).click(),
  ]);
  await page.getByText("Remove demo workspace", { exact: true }).click();
  const remove = page.getByRole("button", { name: "Delete demo permanently" });
  await expect(remove).toBeDisabled();
  await page.getByLabel("DELETE DEMO", { exact: true }).fill("DELETE DEMO");
  await remove.click();
  await expect(remove).toHaveCount(0);
  expect((await requestService(page, "storage", {})).demo_exists).toBe(false);
});
