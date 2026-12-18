import { useEffect, useState } from "react";
import { useApp, Field, type Row } from "../app/context";
import schema from "../../schemas/plan-import.schema.json";
import template from "../../schemas/plan-template.json";
import { Records } from "../components/Records";
import { download, Upload } from "../components/Files";
const specs: Row = schema.properties;
function canonical(doc: Row) {
  return JSON.stringify(doc, (_, v) =>
    v && typeof v === "object" && !Array.isArray(v)
      ? Object.fromEntries(
          Object.keys(v)
            .sort()
            .map((k) => [k, v[k]]),
        )
      : v,
  );
}
const pages = Object.keys(specs).slice(2);
const percent = (x: number | null) =>
  x == null ? "—" : Math.round(x * 100) + "%";
function diff(a: Row, b: Row) {
  return pages
    .filter((k) => canonical(a?.[k]) !== canonical(b?.[k]))
    .map((k) => (
      <details key={k}>
        <summary>{k}</summary>
        <div className="grid">
          <pre>{JSON.stringify(a?.[k], null, 2)}</pre>
          <pre>{JSON.stringify(b?.[k], null, 2)}</pre>
        </div>
      </details>
    ));
}
export function Goals() {
  const { state } = useApp();
  return state.strategy ? <Wizard /> : null;
}
function Wizard() {
  const { state, l, tr, run, notify, busy } = useApp(),
    { draft, versions, changes, scores, active } = state.strategy;
  const [doc, set] = useState<Row>(() => structuredClone(draft || template)),
    [page, step] = useState("plan"),
    [verified, verify] = useState("");
  const [historical, display] = useState<Row>(),
    [asOf, at] = useState(state.today);
  const readGoal = () =>
    new URLSearchParams(location.hash.split("?")[1]).get("goal");
  const [selected, selectGoal] = useState(readGoal);
  useEffect(() => {
    const follow = () => selectGoal(readGoal());
    window.addEventListener("hashchange", follow);
    return () => window.removeEventListener("hashchange", follow);
  }, []);
  const found = selected && scores.some((x: Row) => x.goal.id === selected);
  useEffect(() => {
    if (!selected) return;
    const item = document.getElementById(
      found ? "score-" + selected : "unavailable-goal",
    );
    item?.focus({ preventScroll: true });
    item?.scrollIntoView({ block: "center" });
  }, [selected, found]);
  const [parentDrop, reparent] = useState(false);
  const [archiveReason, reasonForArchive] = useState("");
  const [reason, setReason] = useState(""),
    [impact, cost] = useState(""),
    [evidence, attach] = useState("");
  const entries: Row[] = page === "plan" ? [doc.plan] : doc[page] || [];
  function refresh() {
    set({ ...doc });
  }
  function add(a: Row[]) {
    a.push({ key: crypto.randomUUID() });
    refresh();
  }
  function edit(a: Row[], definition: Row, nested = false): React.ReactNode {
    return a.map((r, i) => (
      <article
        key={r.key || i}
        draggable={page !== "plan" && !nested}
        onDragStart={(e) => e.dataTransfer.setData("text/plain", String(i))}
        onDragOver={(e) => e.preventDefault()}
        onDrop={(e) => {
          e.preventDefault();
          const j = Number(e.dataTransfer.getData("text/plain"));
          if (!e.dataTransfer.types.includes("text/plain") || j === i || nested)
            return;
          if (parentDrop && page === "goals" && a[j]) {
            let cursor: Row | undefined = r;
            const seen = new Set<string>();
            while (cursor) {
              if (cursor === a[j] || seen.has(cursor.key))
                return notify("CYCLE_DETECTED");
              seen.add(cursor.key);
              const key: string = cursor.parent_key;
              cursor = a.find((x) => x.key === key);
            }
            a[j].parent_key = r.key;
            refresh();
            return;
          }
          if (a[j]) {
            a.splice(i, 0, ...a.splice(j, 1));
            refresh();
          }
        }}
      >
        {page !== "plan" && a.length > 1 && (
          <div className="line">
            {[-1, 1].map((delta) => (
              <button
                key={delta}
                type="button"
                disabled={!a[i + delta]}
                onClick={() => {
                  a.splice(i + delta, 0, ...a.splice(i, 1));
                  refresh();
                }}
              >
                {delta < 0
                  ? tr("انتقال به بالا", "Move up")
                  : tr("انتقال به پایین", "Move down")}
              </button>
            ))}
          </div>
        )}
        <div className="form">
          {Object.entries<Row>(definition.properties)
            .filter(([k]) => !["key", "status", "metrics"].includes(k))
            .map(([k, f]) => {
              const links: Row = {
                area_key: doc.areas,
                goal_key: doc.goals,
                resource_key: doc.resources || [],
                milestone_key: doc.milestones || [],
                parent_key: doc.goals,
                prerequisite_key: doc.goals,
                from_key: doc.knowledge_nodes,
                to_key: doc.knowledge_nodes,
              };
              const type =
                f.type[0] && Array.isArray(f.type) ? f.type[0] : f.type;
              const kind =
                (f.enum && type === "integer" ? "int" : f.enum?.join("|")) ||
                f.format ||
                ({ integer: "int", number: "number" } as Row)[type] ||
                (["start", "end", "due_time"].includes(k) ? "time" : "text");
              return links[k] ? (
                <label key={k}>
                  {l(k)}
                  <select
                    value={r[k] || ""}
                    onChange={(e) => {
                      if (k === "parent_key") {
                        let parent = e.target.value;
                        const seen = new Set([r.key]);
                        while (parent) {
                          if (seen.has(parent)) return notify("CYCLE_DETECTED");
                          seen.add(parent);
                          parent = a.find((x) => x.key === parent)?.parent_key;
                        }
                      }
                      r[k] = e.target.value || null;
                      refresh();
                    }}
                  >
                    <option value="">—</option>
                    {links[k]
                      .filter((x: Row) => x !== r)
                      .map((x: Row) => (
                        <option key={x.key} value={x.key}>
                          {x.title}
                        </option>
                      ))}
                  </select>
                </label>
              ) : (
                <Field
                  key={k}
                  name={k}
                  kind={kind}
                  value={r[k]}
                  required={definition.required.includes(k)}
                  onChange={(v) => {
                    r[k] = v;
                    if (k === "start_date" && page === "plan" && v) {
                      const d = new Date(v + "T12:00Z"),
                        m = d.getUTCMonth();
                      d.setUTCFullYear(d.getUTCFullYear() + 1);
                      if (d.getUTCMonth() !== m) d.setUTCDate(0);
                      d.setUTCDate(d.getUTCDate() - 1);
                      r.end_date = d.toISOString().slice(0, 10);
                    }
                    refresh();
                  }}
                />
              );
            })}
        </div>
        {["goals", "milestones"].includes(page) && !nested && (
          <>
            <h3>{l("metrics")}</h3>
            {edit(r.metrics || [], definition.properties.metrics.items, true)}
            <button onClick={() => add((r.metrics ??= []))}>
              + {l("metrics")}
            </button>
          </>
        )}
        {page !== "plan" && (
          <button
            onClick={() => {
              a.splice(i, 1);
              refresh();
            }}
          >
            {tr("حذف از پیش‌نویس", "Remove from draft")}
          </button>
        )}
      </article>
    ));
  }
  const serialized = canonical(doc),
    saved = canonical(draft) === serialized;
  const [cal, setCal] = useState<Row>();
  const published = active ? JSON.parse(versions[0].snapshot_json) : {};
  return (
    <>
      <section>
        <div className="line">
          <h2>{doc.plan.title}</h2>
          <button
            onClick={async () => {
              const result = await run("calibration", {}, true);
              if (result) setCal({ ...result, revision: state.revision });
            }}
          >
            {tr("کالیبراسیون ۱۴ روز", "14-day calibration")}
          </button>
          {cal?.revision === state.revision && cal && (
            <section className="full">
              <p>
                {tr(
                  "فقط روزهای دارای ثبت، میانگین دقیقه",
                  "Logged days only · mean minutes",
                )}{" "}
                {cal.mean ?? "—"} · {cal.days}/14
              </p>
              <p>
                {tr(
                  "موضوعات دارای شاهد ارزیابی",
                  "Topics with assessment evidence",
                )}{" "}
                {cal.verified} / {cal.topics}
              </p>
              <table>
                <tbody>
                  {cal.series.map((r: Row) => (
                    <tr key={r.day}>
                      <td>{r.day}</td>
                      <td>
                        {r.seconds === null ? "—" : Math.round(r.seconds / 60)}
                      </td>
                      <td>{r.outputs ?? "—"}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
              {cal.days >= 7 && (
                <button
                  onClick={() => {
                    doc.plan.weekly_minutes = cal.weekly;
                    refresh();
                    verify("");
                  }}
                >
                  {tr(
                    "اعمال میانگین هفتگی در پیش‌نویس",
                    "Use weekly equivalent in draft",
                  )}{" "}
                  · {cal.weekly}
                </button>
              )}
            </section>
          )}
          <span className="badge">
            {tr("پیش‌نویس", "Draft")} ·{" "}
            {doc.areas.reduce(
              (s: number, r: Row) => s + (r.allocation_bp || 0),
              0,
            ) / 100}
            %
          </span>
          <button
            className="primary push"
            disabled={busy}
            onClick={() => run("draft", { doc })}
          >
            {tr("ذخیره پیش‌نویس", "Save draft")}
          </button>
        </div>
        <p>
          {tr(
            "روز اول · وضعیت و ظرفیت  /  روز دوم · اهداف و منابع  /  ۱۴ روز تنظیم ظرفیت  /  بازبینی فصلی",
            "Day 1 · capacity and assessment / Day 2 · goals and resources / 14 days of calibration / Quarterly review",
          )}
        </p>
        <div className="line">
          {pages.concat("preview").map((k) => (
            <button
              key={k}
              className={k === page ? "chosen" : ""}
              onClick={() => step(k)}
            >
              {l(k)}
            </button>
          ))}
        </div>
        {page !== "preview" ? (
          <>
            {page === "goals" && (
              <label>
                <input
                  type="checkbox"
                  checked={parentDrop}
                  onChange={(e) => reparent(e.target.checked)}
                />
                {tr(
                  "کشیدن هدف روی هدف دیگر برای تعیین والد",
                  "Drop onto another goal to change parent",
                )}
              </label>
            )}
            {page === "seasons" && (
              <p>
                {tr(
                  "سقف روزانه و هفتگی فقط در تاریخ‌های این فصل اعمال می‌شود. استراحت ظرفیت را صفر می‌کند.",
                  "Season caps apply on these dates. Rest sets capacity to zero.",
                )}
              </p>
            )}
            {page === "calendar_events" && (
              <p>
                {tr(
                  "برای آزمون یا زمان غیرقابل استفاده، مقدار ثابت یا مسدود کردن ظرفیت را ۱ بگذارید.",
                  "For exams and unavailable time, set fixed or blocks capacity to 1.",
                )}
              </p>
            )}
            {edit(entries, specs[page].items || specs[page])}
            {page !== "plan" && (
              <button
                onClick={() => {
                  doc[page] ??= [];
                  add(doc[page]);
                }}
              >
                + {l(page)}
              </button>
            )}
          </>
        ) : (
          <>
            {diff(published, doc)}
            <button
              disabled={busy}
              onClick={async () => {
                if (await run("validate_plan", { doc, publish: true }, true))
                  verify(serialized);
              }}
            >
              {tr("اعتبارسنجی پیش از انتشار", "Validate for publication")}
            </button>
            {verified === serialized &&
              (saved ? (
                active ? (
                  <>
                    <Field name="reason" value={reason} onChange={setReason} />
                    <Field name="impact" value={impact} onChange={cost} />
                    <Field name="evidence" value={evidence} onChange={attach} />
                    <button
                      onClick={() =>
                        run("request_change", { reason, impact, evidence })
                      }
                    >
                      {tr("درخواست تغییر", "Request change")}
                    </button>
                  </>
                ) : (
                  <button
                    className="primary"
                    disabled={busy}
                    onClick={async () =>
                      (await confirm(
                        tr("نسخه منتشر شود؟", "Publish version?"),
                      )) && run("publish")
                    }
                  >
                    {tr("انتشار", "Publish")}
                  </button>
                )
              ) : (
                <p>
                  {tr("ابتدا پیش‌نویس را ذخیره کنید", "Save the draft first")}
                </p>
              ))}
          </>
        )}
      </section>
      <section>
        <div className="line">
          <Upload
            label={tr("پیش‌نمایش وارد کردن", "Preview import")}
            accept=".json"
            read={async (text) => {
              try {
                const v = JSON.parse(text);
                if (await run("validate_plan", { doc: v }, true)) {
                  set(v);
                  step("preview");
                }
              } catch {
                notify("JSON");
              }
            }}
          />
          {[
            ["plan-template", template],
            ["plan-import.schema", schema],
            ["annual-plan", doc],
          ].map(([k, v]) => (
            <button key={String(k)} onClick={() => download(k + ".json", v)}>
              {String(k)} ↓
            </button>
          ))}
        </div>
      </section>
      {selected && !found && (
        <p id="unavailable-goal" tabIndex={-1} role="status">
          {tr(
            "این هدف در نسخهٔ فعال در دسترس نیست.",
            "This goal is unavailable in the active version.",
          )}
        </p>
      )}
      {scores.length > 0 && (
        <section>
          <h2>{l("goals")}</h2>
          {scores.map((x: Row) => (
            <article
              key={x.goal.id}
              id={"score-" + x.goal.id}
              tabIndex={-1}
              aria-current={selected === x.goal.id ? "true" : undefined}
              className={selected === x.goal.id ? "linked-goal" : undefined}
            >
              {x.goal.title} · {percent(x.value)} ·{" "}
              {tr("پوشش معیارها", "Metric coverage")} {percent(x.coverage)}
              {x.goal.parent_goal_id && (
                <p>
                  {tr("زیرهدف", "Child of")} ·{" "}
                  {
                    scores.find((g: Row) => g.goal.id === x.goal.parent_goal_id)
                      ?.goal.title
                  }
                </p>
              )}
              {x.milestones.map((m: Row) => (
                <p key={m.id}>
                  {m.title} · {m.due_date} · {percent(m.value)} ·{" "}
                  {tr("پوشش", "Coverage")} {percent(m.coverage)}
                </p>
              ))}
            </article>
          ))}
        </section>
      )}
      {changes.map((c: Row) => (
        <section key={c.id}>
          <strong>
            {c.reason} · {l(c.status)}
          </strong>
          {diff(published, JSON.parse(c.patch_json))}
          <p>
            {c.evidence} · {c.impact_json} ·{" "}
            {new Date(c.effective_after_ms).toLocaleString()}
          </p>
          {c.base_version_id !== active &&
            ["pending", "approved"].includes(c.status) && (
              <button
                onClick={async () => {
                  if (
                    await confirm(
                      tr(
                        "محتوای درخواست برای مقایسه با نسخهٔ فعال در ویرایشگر باز شود؟",
                        "Load requested contents for comparison with the active version? Unsaved edits will be replaced.",
                      ),
                    )
                  ) {
                    set(JSON.parse(c.patch_json));
                    verify("");
                    step("preview");
                    setReason(c.reason);
                    cost("");
                    attach(c.evidence || "");
                  }
                }}
              >
                {tr("مقایسه پیش از درخواست تازه", "Compare for a new request")}
              </button>
            )}
          {c.status === "pending" && (
            <div className="line">
              {["approved", "rejected", "cancelled"].map((decision) => (
                <button
                  key={decision}
                  disabled={
                    decision === "approved" && c.base_version_id !== active
                  }
                  onClick={async () => {
                    const override =
                      decision === "approved" &&
                      state.now < c.effective_after_ms;
                    if (
                      !override ||
                      (await confirm(
                        tr(
                          "مهلت انتظار نادیده گرفته شود؟",
                          "Override waiting period?",
                        ),
                      ))
                    )
                      void run("decide", { id: c.id, decision, override });
                  }}
                >
                  {l(decision)}
                </button>
              ))}
            </div>
          )}
          {c.status === "approved" && c.base_version_id === active && (
            <button onClick={() => run("apply", { id: c.id })}>
              {tr("اعمال و انتشار", "Apply and publish")}
            </button>
          )}
        </section>
      ))}
      {versions.map((v: Row) => (
        <section key={v.id}>
          <h2>V{v.version_no}</h2>
          <p>
            {v.id === active
              ? l("active")
              : v.archive_reason
                ? l("archived") + " · " + v.archive_reason
                : l("superseded")}
          </p>
          <button
            onClick={() =>
              download(
                "plan-v" + v.version_no + ".json",
                JSON.parse(v.snapshot_json),
              )
            }
          >
            JSON ↓
          </button>
          {v.id !== active && !v.archive_reason && (
            <details>
              <summary>{tr("بایگانی نسخه", "Archive version")}</summary>
              <Field
                name="reason"
                value={archiveReason}
                onChange={(v) => reasonForArchive(v || "")}
              />
              <button
                disabled={!archiveReason.trim()}
                onClick={async () => {
                  if (
                    (await confirm(
                      tr(
                        "بایگانی بدون حذف تاریخچه؟",
                        "Archive and retain history?",
                      ),
                    )) &&
                    (await run("archive_version", {
                      id: v.id,
                      reason: archiveReason,
                      confirm: true,
                    }))
                  )
                    reasonForArchive("");
                }}
              >
                {tr("تأیید", "Confirm")}
              </button>
            </details>
          )}
          <details>
            <summary>{tr("پیشرفت تاریخی", "Historical progress")}</summary>
            <input
              aria-label={tr("تا تاریخ", "As of")}
              type="date"
              value={asOf}
              onChange={(e) => {
                at(e.target.value);
                display(undefined);
              }}
            />
            <button
              onClick={async () => {
                const values = await run(
                  "version_scores",
                  { id: v.id, as_of: asOf },
                  true,
                );
                if (values) display({ id: v.id, values });
              }}
            >
              {tr("محاسبه", "Calculate")}
            </button>
            {historical?.id === v.id &&
              historical?.values.map((s: Row) => (
                <p key={s.goal.id}>
                  {s.goal.title} ·{" "}
                  {s.value == null ? "—" : Math.round(s.value * 100) + "%"} ·{" "}
                  {s.sources.length} {tr("شاهد مستقل", "unique sources")}
                </p>
              ))}
          </details>
          <code>{v.snapshot_hash}</code>
          {diff(published, JSON.parse(v.snapshot_json))}
          <button
            onClick={() => {
              set(JSON.parse(v.snapshot_json));
              step("preview");
            }}
          >
            {tr("کپی در ویرایشگر", "Clone into editor")}
          </button>
        </section>
      ))}
      {active && (
        <>
          <p>
            {tr(
              "برای شاهد مشترک، شناسه ارزیابی را پس از پیشوند زیر در منبع ثبت کنید.",
              "For shared evidence, enter the assessment ID after this prefix in Source.",
            )}{" "}
            <code>assessment:</code>
          </p>
          <Records t="metric_observations" />
          <Records t="goal_knowledge_links" />
        </>
      )}
    </>
  );
}
export function Roadmap() {
  const { state, rows, fmt, tr, go, l } = useApp();
  const [zoom, set] = useState(4),
    [scenario, choose] = useState("");
  const all = rows("visions");
  const entries = all.filter((v) => !scenario || v.scenario === scenario);
  const scenarios = [...new Set(all.map((v) => v.scenario).filter(Boolean))];
  // Each unit spans a real year, quarter or month. Keep the current day in view even
  // when a scenario extends outside the default five-year horizon.
  const now = new Date(state.today + "T00:00Z");
  const year = now.getUTCFullYear();
  const future = Math.max(
    year + 5,
    ...entries.map(
      (v) =>
        Number((v.horizon_end || v.horizon_start || state.today).slice(0, 4)) +
        1,
    ),
  );
  const first = Math.min(
    year,
    ...entries.map((v) => Number((v.horizon_start || state.today).slice(0, 4))),
  );
  const count = (future - first) * zoom;
  const dateAt = (i: number) => Date.UTC(first, (i * 12) / zoom, 1);
  const position = (time: number) =>
    (100 * (time - dateAt(0))) / (dateAt(count) - dateAt(0));
  const width = Math.min(85000, count * 128);
  const onAxis = entries.filter((v) => v.horizon_start);
  const point = (s: string) => position(Date.parse(s + "T00:00Z"));
  return (
    <>
      <section>
        <div className="line">
          {[1, 4, 12].map((z, i) => (
            <button
              key={z}
              className={z === zoom ? "chosen" : ""}
              onClick={() => set(z)}
            >
              {tr(["سال", "فصل", "ماه"][i], ["Year", "Quarter", "Month"][i])}
            </button>
          ))}
        </div>
        <article className="line">
          ◉ {tr("اکنون", "Now")} · {fmt(state.today)}
          {scenarios.length > 0 && (
            <select
              aria-label={l("scenario")}
              value={scenario}
              onChange={(e) => choose(e.target.value)}
            >
              <option value="">{tr("همه مسیرها", "All scenarios")}</option>
              {scenarios.map((s) => (
                <option key={s}>{s}</option>
              ))}
            </select>
          )}
        </article>
        {onAxis.length > 0 && (
          <div
            style={{ overflowX: "auto" }}
            tabIndex={0}
            role="region"
            aria-label={l("roadmap")}
          >
            <div
              style={{
                position: "relative",
                minWidth: width,
                paddingBlockEnd: 12,
              }}
            >
              <div
                style={{
                  position: "absolute",
                  top: 0,
                  bottom: 0,
                  insetInlineStart: point(state.today) + "%",
                  borderInlineStart: "2px dashed var(--accent)",
                }}
              />
              <div style={{ position: "relative", height: 42 }}>
                {Array.from({ length: count }, (_, i) => i)
                  .filter((i) => i % Math.max(1, Math.ceil(count / 650)) === 0)
                  .map((i) => (
                    <small
                      key={i}
                      style={{
                        position: "absolute",
                        insetInlineStart: position(dateAt(i)) + "%",
                        whiteSpace: "nowrap",
                      }}
                    >
                      {fmt(new Date(dateAt(i)).toISOString().slice(0, 10))}
                    </small>
                  ))}
              </div>
              {onAxis.map((v) => {
                const left = point(v.horizon_start);
                const span = point(v.horizon_end || v.horizon_start) - left;
                return (
                  <div
                    key={v.id}
                    style={{
                      position: "relative",
                      height: 58,
                      borderBottom: "1px solid var(--line)",
                    }}
                  >
                    <div
                      style={{
                        position: "absolute",
                        top: 35,
                        insetInlineStart: left + "%",
                        width: span + "%",
                        minWidth: 10,
                        height: 9,
                        borderRadius: 5,
                        background: "var(--accent)",
                        opacity: v.status === "confirmed" ? 1 : 0.5,
                      }}
                    />
                    <button
                      className="plain"
                      style={{
                        position: "absolute",
                        insetInlineStart:
                          Math.min(left, Math.max(0, 100 - 23000 / width)) +
                          "%",
                        maxWidth: 220,
                        whiteSpace: "nowrap",
                        overflow: "hidden",
                        textOverflow: "ellipsis",
                      }}
                      onClick={() => {
                        const panel = document.getElementById(
                          "vision-" + v.id,
                        ) as HTMLDetailsElement;
                        panel.open = true;
                        panel.scrollIntoView({ block: "nearest" });
                        panel.querySelector("summary")?.focus();
                      }}
                    >
                      {v.title} · {l(v.status || "possible")}
                    </button>
                  </div>
                );
              })}
            </div>
          </div>
        )}
        {[...entries]
          .sort((a, b) =>
            (a.horizon_start || "Z").localeCompare(b.horizon_start || "Z"),
          )
          .map((v) => (
            <details
              key={v.id}
              id={"vision-" + v.id}
              style={{
                paddingBlock: 8,
                borderInlineStart: "3px solid var(--accent)",
                paddingInlineStart: 20,
              }}
            >
              <summary>
                {v.horizon_start ? fmt(v.horizon_start) : "TBD"} · {v.title} ·{" "}
                {v.scenario}
              </summary>
              {[
                "horizon_end",
                "why",
                "risk",
                "outputs",
                "prerequisite",
                "next_action",
                "notes",
              ].map((k) =>
                v[k] ? (
                  <p key={k}>
                    <b>{l(k)}</b> ·{" "}
                    {k === "prerequisite"
                      ? all.find((x) => x.id === v[k])?.title || v[k]
                      : k === "horizon_end"
                        ? fmt(v[k])
                        : v[k]}
                  </p>
                ) : null,
              )}
              <button
                onClick={() =>
                  go(
                    v.goal_id
                      ? "goals?goal=" + encodeURIComponent(v.goal_id)
                      : "goals",
                  )
                }
              >
                {v.goal_id
                  ? tr("نمایش هدف مرتبط", "View linked goal")
                  : tr("اهداف", "Goals")}
              </button>
            </details>
          ))}
      </section>
      <Records t="visions" />
    </>
  );
}
