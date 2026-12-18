import { periodStart } from "../contracts/period";
import { useState, useEffect } from "react";
import { Field, useApp, type Row } from "../app/context";
import { Tabs, Import, Export } from "../components/Tools";
import { Records } from "../components/Records";
import { download } from "../components/Files";
import { parseIcs, writeIcs } from "../contracts/ics";
export const shift = (d: string, n: number) =>
  new Date(Date.parse(d + "T12:00Z") + n * 86400000).toISOString().slice(0, 10);
export function Blocks({ p }: { p: Row }) {
  const { tr, l, prefs } = useApp();
  const clock = (m: number) =>
    new Date(m * 60000).toLocaleTimeString([], {
      timeZone: prefs.timezone || "UTC",
      hour: "2-digit",
      minute: "2-digit",
    });
  return (
    <>
      <strong>
        {p.total} / {p.capacity} {tr("دقیقه", "min")}
      </strong>
      {p.strategy && (
        <small>
          {" "}
          · {l(p.strategy)} · {p.expansions}{" "}
          {tr("حالت بررسی‌شده", "placements checked")}
        </small>
      )}
      {p.blocks.map((b: Row, i: number) => (
        <article key={b.id}>
          <div className="line">
            <span className="badge">{i < 3 ? i + 1 : "·"}</span>
            <b>{b.title}</b>
            {p.stretch === b.id && (
              <small>{tr("اضافی و اختیاری", "Optional stretch")}</small>
            )}
            <bdi className="push">
              {clock(b.start)} – {clock(b.end)}
            </bdi>{" "}
            {b.uncertain ? "≈" : ""}
            {b.estimate}′
          </div>
          {p.conditional
            ?.filter(([id]: string[]) => id === b.id)
            .map(([, pre]: string[]) => (
              <small key={pre}>
                {tr("فقط پس از تکمیل", "Only after completing")}{" "}
                <bdi>{pre}</bdi>
              </small>
            ))}
          <details>
            <summary>{tr("دلیل پیشنهاد", "Why this action")}</summary>
            {tr(
              "اولویت · فوریت · فاصله از سهم · آمادگی · تداوم",
              "Priority · urgency · allocation gap · readiness · continuity",
            )}
            <p dir="ltr">
              {b.factors.map((n: number) => n.toFixed(2)).join(" · ")} →{" "}
              {b.score.toFixed(2)}
            </p>
          </details>
        </article>
      ))}
      {p.continuing_from && (
        <p>
          {tr(
            "ادامهٔ تعهد قبلی بدون رزرو تکراری. تأیید برای تشخیص وقفه روز کاری محسوب می‌شود.",
            "Continuing an earlier commitment without duplicate time. Accepting counts as a planned workday for recovery.",
          )}{" "}
          · {p.continuing_from}
        </p>
      )}
      {p.conflicts.length > 0 && (
        <p className="danger">
          {tr("تعارض موعد", "Deadline conflict")} · {p.conflicts.join(" / ")}
        </p>
      )}
      {p.unscheduled.map(([title, k]: string[], i: number) => (
        <p key={i}>
          {title} · {l(k)}
        </p>
      ))}
    </>
  );
}
export function Planner({
  recover = false,
  weekly = false,
  date,
}: {
  recover?: boolean;
  weekly?: boolean;
  date?: string;
}) {
  const { state, run, tr, rows, l } = useApp();
  const [week, setWeek] = useState(weekly);
  const [page, setPage] = useState(0);
  const [changes, change] = useState<Record<string, Row>>({});
  const missed: Row[] =
    state.overdue ??
    rows("tasks").filter(
      (t) =>
        t.due_date &&
        t.due_date < state.today &&
        !["cancelled", "done"].includes(t.status),
    );
  const [cfg, set] = useState<Row>({
      date: date ?? state.today,
      mode: recover ? "minimum" : "standard",
    }),
    [p, show] = useState<Row>();
  return (
    <section>
      <h2>{tr("برنامه پیشنهادی", "Plan suggestion")}</h2>
      {!recover && (
        <div className="line">
          <label>
            <input
              type="checkbox"
              checked={week}
              onChange={(e) => {
                setWeek(e.target.checked);
                show(undefined);
                set({
                  ...cfg,
                  stretch_task: null,
                  manual_task: null,
                  manual_start: null,
                  redistribute: false,
                });
              }}
            />
            {tr("پیشنهاد هفت روزه", "Plan seven days")}
          </label>
          {week && (
            <label>
              <input
                type="checkbox"
                checked={!!cfg.redistribute}
                onChange={(e) => {
                  set({ ...cfg, redistribute: e.target.checked });
                  show(undefined);
                }}
              />
              {tr(
                "بازتوزیع روزهای قبلاً تأیید شده با حفظ نسخه قبلی",
                "Replan accepted days and preserve history",
              )}
            </label>
          )}
        </div>
      )}
      {recover && (
        <>
          <div className="line">
            <strong>
              {missed.length} {tr("عقب‌افتاده", "overdue")}
            </strong>
            <button disabled={page === 0} onClick={() => setPage(page - 1)}>
              − 25
            </button>
            <span>
              {Math.min(page * 25 + 1, missed.length)} –{" "}
              {Math.min(page * 25 + 25, missed.length)}
            </span>
            <button
              disabled={(page + 1) * 25 >= missed.length}
              onClick={() => setPage(page + 1)}
            >
              + 25
            </button>
            {missed.some((r) => r.triage === "expired") && (
              <button
                onClick={() => {
                  const next = { ...changes };
                  for (const r of missed)
                    if (r.triage === "expired")
                      next[r.id] = { id: r.id, action: "skip" };
                  change(next);
                  show(undefined);
                }}
              >
                {tr(
                  "پیشنهاد رد تمام تکرارهای منقضی",
                  "Propose skipping all expired repeats",
                )}
              </button>
            )}
            <button
              disabled={!Object.keys(changes).length}
              onClick={() => {
                change({});
                show(undefined);
              }}
            >
              {tr("پاک کردن انتخاب‌ها", "Clear selections")}
            </button>
          </div>
          {Object.keys(changes).length > 0 && (
            <details>
              <summary>
                {Object.keys(changes).length}{" "}
                {tr("تغییر در انتظار تأیید", "changes awaiting approval")}
              </summary>
              {missed
                .filter((r) => changes[r.id])
                .map((r) => (
                  <p key={r.id}>
                    {r.title} · {r.due_date} · {l(r.triage)} →{" "}
                    {l(changes[r.id].action)}{" "}
                    {changes[r.id].action === "defer" && changes[r.id].date}
                  </p>
                ))}
            </details>
          )}
        </>
      )}
      {recover &&
        missed.slice(page * 25, page * 25 + 25).map((r) => (
          <article key={r.id} className="line">
            <b>
              {r.title} · {r.due_date}
            </b>
            {r.fixed ? (
              <small>{l("fixed")}</small>
            ) : (
              <select
                aria-label={r.title}
                value={changes[r.id]?.action || "keep"}
                onChange={(e) => {
                  const action = e.target.value;
                  show(undefined);
                  change({
                    ...changes,
                    [r.id]: {
                      id: r.id,
                      action,
                      date: shift(state.today, 1),
                      title: r.title + " · 2",
                      minutes: Math.max(1, (r.estimated_minutes || 0) - 10),
                    },
                  });
                }}
              >
                {[
                  "keep",
                  "defer",
                  ...(r.triage === "essential" ? [] : ["cancel"]),
                  ...(r.triage === "expired" ? ["skip"] : []),
                  ...(!r.occurrence_key && r.estimated_minutes > 1
                    ? ["split"]
                    : []),
                ].map((k) => (
                  <option key={k} value={k}>
                    {l(k)}
                  </option>
                ))}
              </select>
            )}
            {changes[r.id]?.action === "defer" && (
              <input
                type="date"
                aria-label={l("defer")}
                min={shift(cfg.date, 1)}
                value={changes[r.id].date}
                onChange={(e) => {
                  change({
                    ...changes,
                    [r.id]: { ...changes[r.id], date: e.target.value },
                  });
                  show(undefined);
                }}
              />
            )}
            {changes[r.id]?.action === "split" && (
              <small>
                {tr(
                  "دقیقه منتقل‌شده به فردا",
                  "Minutes deferred until tomorrow",
                )}{" "}
                · {changes[r.id].minutes}
              </small>
            )}
          </article>
        ))}
      <div className="form">
        {Object.entries({
          date: "date",
          mode: "standard|minimum|deep|rest",
          start: "time",
          end: "time",
          reserve: "int",
          cap: "int",
          weekly_cap: "int",
          ...(!week && !recover
            ? {
                manual_task: "@tasks",
                manual_start: "time",
                stretch_task: "@tasks",
              }
            : {}),
        }).map(([k, kind]) => (
          <Field
            key={k}
            name={k}
            kind={kind}
            value={cfg[k]}
            onChange={(v) => {
              set({ ...cfg, [k]: v });
              show(undefined);
            }}
          />
        ))}
      </div>
      {!week && !recover && (
        <small>
          {tr(
            "کار اضافی باید بدون موعد و دارای تخمین باشد. تنها در زمان باقی‌مانده می‌گنجد و تعهد محسوب نمی‌شود.",
            "An optional stretch task needs an estimate and no deadline. It uses spare capacity and creates no obligation.",
          )}
        </small>
      )}
      <p>
        {tr(
          "یک بازه تعیین کنید یا از ظرفیت هفتگی استفاده کنید.",
          "Enter a window or use your weekday capacity.",
        )}
      </p>
      <button
        onClick={async () =>
          show(
            await run(
              recover ? "preview_recovery" : week ? "preview_week" : "proposal",
              recover
                ? { input: cfg, changes: Object.values(changes) }
                : week
                  ? { input: cfg }
                  : cfg,
              true,
            ),
          )
        }
      >
        {tr("پیشنهاد", "Generate proposal")}
      </button>
      {p && (
        <>
          {week ? (
            <>
              <h3>
                {p.total}′ · {tr("زمان تازه پیشنهادی", "Newly proposed time")}
              </h3>
              {p.trials && (
                <article>
                  <strong>
                    {tr("راهبرد انتخابی", "Selected strategy")} ·{" "}
                    {l(p.strategy)}
                  </strong>
                  <p>
                    {tr(
                      "موعد ثابت · به‌موقع · تعداد · دقیقه",
                      "Fixed · on time · items · minutes",
                    )}
                  </p>
                  {p.trials.map((v: Row) => (
                    <p key={v.strategy}>
                      {l(v.strategy)} · {v.result.join(" · ")}
                    </p>
                  ))}
                </article>
              )}
              {p.days.map((day: Row) => (
                <details key={day.date}>
                  <summary>
                    {day.date} · {l(day.status)} ·{" "}
                    {day.plan?.total ?? day.minutes ?? "—"}′
                  </summary>
                  {day.status === "retained" && day.fits_windows !== true && (
                    <p className="danger">
                      {day.fits_windows === false
                        ? tr(
                            "زمان‌بندی قبلی با شرایط فعلی ناسازگار است. بازتوزیع را بررسی کنید.",
                            "Prior blocks conflict with current constraints. Review redistribution.",
                          )
                        : tr("ظرفیت نامعلوم", "Capacity unknown")}
                    </p>
                  )}
                  {day.retained_conflicts?.map((item: Row, i: number) => (
                    <p key={i} className="danger">
                      {item.title} · {l(item.reason)} · <bdi>{item.id}</bdi>
                    </p>
                  ))}
                  {day.plan && <Blocks p={day.plan} />}
                </details>
              ))}
            </>
          ) : (
            <Blocks p={p} />
          )}
          <button
            className="primary"
            onClick={async () => {
              if (
                await run(
                  recover ? "recover" : week ? "accept_week" : "accept",
                  {
                    proposal: p,
                    input: cfg,
                    changes: Object.values(changes),
                  },
                )
              ) {
                setPage(0);
                change({});
                show(undefined);
              }
            }}
          >
            {tr("تأیید برنامه", "Accept plan")}
          </button>
        </>
      )}
    </section>
  );
}
export function TaskList() {
  const { tr, state, run, edit, l, rows, go } = useApp();
  const [ids, pick] = useState<string[]>([]),
    [undo, remember] = useState<string[]>([]),
    [priority, rank] = useState("normal");
  async function apply(action: string, selected = ids) {
    if (
      action === "cancel" &&
      !(await confirm(
        tr("کارهای انتخابی لغو شوند؟", "Cancel the selected tasks?"),
      ))
    )
      return;
    const changes = await run("change_tasks", {
      ids: selected,
      action,
      priority,
      confirm: action === "cancel" || action === "complete",
      date: shift(state.today, 1),
    });
    if (changes) {
      pick([]);
      remember(changes);
    }
  }
  const [view, select] = useState("all"),
    [area, choose] = useState("");
  return (
    <>
      <section>
        <div className="line">
          {[
            "all",
            "inbox",
            "today",
            "upcoming",
            "backlog",
            "in_progress",
            "blocked",
            "deferred",
            "overdue",
            "done",
            "cancelled",
          ].map((k) => (
            <button
              key={k}
              className={view === k ? "chosen" : ""}
              onClick={() => select(k)}
            >
              {l(k)}
            </button>
          ))}
          <select
            aria-label={l("areas")}
            value={area}
            onChange={(e) => choose(e.target.value)}
          >
            <option value="">{l("areas")}</option>
            {state.options.life_areas?.map((a) => (
              <option key={a.id} value={a.id}>
                {a.title}
              </option>
            ))}
          </select>
        </div>
      </section>
      {(ids.length > 0 || undo.length > 0) && (
        <section className="line">
          {!!ids.length && (
            <>
              <b>
                {ids.length} {tr("انتخاب", "selected")}
              </b>
              <button onClick={() => pick([])}>
                {tr("پاک کردن انتخاب‌ها", "Clear selections")}
              </button>
              <select
                aria-label={l("priority")}
                value={priority}
                onChange={(e) => rank(e.target.value)}
              >
                {["low", "normal", "high", "critical"].map((x) => (
                  <option key={x} value={x}>
                    {l(x)}
                  </option>
                ))}
              </select>
              <button onClick={() => apply("priority")}>
                {tr("تغییر اولویت", "Set priority")}
              </button>
              <button onClick={() => apply("defer")}>
                {tr("تا فردا", "Until tomorrow")}
              </button>
              <button onClick={() => apply("order")}>
                {tr("چیدن به ترتیب انتخاب", "Order by selection")}
              </button>
              <button onClick={() => apply("cancel")}>
                {tr("لغو کارها", "Cancel tasks")}
              </button>
            </>
          )}
          {!!undo.length && (
            <button
              onClick={async () => {
                if (await run("undo_tasks", { events: undo })) remember([]);
              }}
            >
              {tr("واگرد آخرین تغییر گروهی", "Undo last batch")}
            </button>
          )}
        </section>
      )}
      <Records
        t="tasks"
        taskView={{ bucket: view, area }}
        custom={(r) => (
          <>
            {!["done", "cancelled"].includes(r.status) && (
              <label>
                <input
                  type="checkbox"
                  checked={ids.includes(r.id)}
                  disabled={ids.length >= 100 && !ids.includes(r.id)}
                  onChange={(e) =>
                    pick(
                      e.target.checked
                        ? [...ids, r.id]
                        : ids.filter((v) => v !== r.id),
                    )
                  }
                />
                {tr("انتخاب گروهی", "Select for batch")}{" "}
                {ids.includes(r.id) ? ids.indexOf(r.id) + 1 : ""}
              </label>
            )}
            {r.due_date &&
              r.due_date < state.today &&
              !["done", "cancelled"].includes(r.status) && (
                <small className="danger">
                  {tr("سررسید گذشته", "Overdue")}
                </small>
              )}
            <p>
              {r.next_action} {r.estimated_minutes && r.estimated_minutes + "′"}
            </p>
            <div className="line">
              {!["done", "cancelled"].includes(r.status) && (
                <button
                  className="primary"
                  onClick={async () => {
                    if (
                      await run("start", {
                        mode: "quick",
                        task_id: r.id,
                        resource_id: r.resource_id,
                      })
                    )
                      go("focus");
                  }}
                >
                  {tr("شروع ۵ دقیقه", "Start 5 minutes")}
                </button>
              )}
              {!["cancelled", "done"].includes(r.status) && (
                <button onClick={() => apply("complete", [r.id])}>
                  ✓ {tr("انجام شد", "Complete")}
                </button>
              )}
              {["done", "cancelled"].includes(r.status) && (
                <button onClick={() => apply("reopen", [r.id])}>
                  {tr("بازگشایی", "Reopen")}
                </button>
              )}
              <button
                onClick={() =>
                  edit("tasks", {
                    parent_task_id: r.id,
                    status: "todo",
                    area_id: r.area_id,
                  })
                }
              >
                + {tr("زیرکار", "Subtask")}
              </button>
              {!r.fixed &&
                !r.occurrence_key &&
                !["done", "cancelled"].includes(r.status) &&
                r.estimated_minutes > 1 && (
                  <button
                    onClick={() => {
                      const title = prompt(l("title"));
                      const minutes = Number(prompt(l("estimated_minutes")));
                      if (title && minutes)
                        void run("split", { id: r.id, title, minutes });
                    }}
                  >
                    {l("split")}
                  </button>
                )}
              {!r.fixed && !["cancelled", "done"].includes(r.status) && (
                <>
                  <button onClick={() => apply("defer", [r.id])}>
                    {tr("تا فردا", "Until tomorrow")}
                  </button>
                  {r.priority !== "critical" && (
                    <button onClick={() => apply("cancel", [r.id])}>
                      {tr("لغو کار", "Cancel task")}
                    </button>
                  )}
                </>
              )}
            </div>
          </>
        )}
      />
      <Export t="tasks" data={rows("tasks")} />
    </>
  );
}
export function Rules() {
  const { run, state, tr } = useApp();
  return (
    <>
      <Records
        t="recurrence_rules"
        custom={(r) =>
          r.task_id &&
          !r.paused && (
            <>
              <button
                onClick={async () => {
                  if (
                    await confirm(
                      tr(
                        "رخدادهای هفت روز آینده ساخته شوند؟",
                        "Generate matching instances for the coming seven days?",
                      ),
                    )
                  )
                    await run("next_occurrences", { id: r.id });
                }}
              >
                {tr("هفت روز آینده", "Next seven days")}
              </button>
              <button
                onClick={() =>
                  run("occurrence", { id: r.id, date: state.today })
                }
              >
                {tr("ایجاد رخداد امروز", "Create today’s occurrence")}
              </button>
            </>
          )
        }
      />
      <Records t="recurrence_exceptions" />
    </>
  );
}
export function Today() {
  const { state } = useApp();
  return (
    <Tabs
      tabs={{
        tasks: <TaskList />,
        proposal: (
          <>
            {state.day && (
              <section>
                <Blocks p={JSON.parse(state.day.proposal_json)} />
              </section>
            )}
            <Planner />
          </>
        ),
        capacity_profiles: null,
        task_dependencies: null,
        task_knowledge_links: null,
        habits: (
          <>
            <Records t="habits" />
            <Records t="habit_logs" />
          </>
        ),
        recurrence_rules: <Rules />,
      }}
    />
  );
}
export function Calendar() {
  const { state, tr, fmt, run, l, edit, prefs } = useApp();
  const [from, set] = useState(state.today),
    [span, view] = useState(7),
    [events, show] = useState<Row[]>([]);
  const zone = prefs.timezone || "UTC";
  const first = span === 31 ? periodStart(from, "monthly", prefs) : from;
  const start =
    span === 7 || span === 31 ? periodStart(first, "weekly", prefs) : first;
  const next =
    span === 31
      ? periodStart(shift(first, 32), "monthly", prefs)
      : shift(start, span);
  const length =
    span === 31
      ? 7 * Math.ceil((Date.parse(next) - Date.parse(start)) / 604800000)
      : span;
  useEffect(() => {
    let live = true;
    void run(
      "calendar",
      { from: start, to: shift(start, length - 1) },
      true,
    ).then((x) => {
      if (live) show(x || []);
    });
    return () => {
      live = false;
    };
  }, [start, length, zone, state.revision]);
  const formatDay = new Intl.DateTimeFormat("sv-SE", { timeZone: zone });
  const ranges = events.map((e) => ({
    e,
    first: formatDay.format(e.start_at_ms),
    last: formatDay.format(e.end_at_ms - 1),
  }));
  const clock = (x: number) =>
    new Date(x).toLocaleTimeString([], {
      timeZone: zone,
      hour: "2-digit",
      minute: "2-digit",
    });
  return (
    <Tabs
      tabs={{
        calendar: (
          <section>
            <div className="line">
              {[1, 7, 31, 90].map((n, i) => (
                <button
                  key={n}
                  className={span === n ? "chosen" : ""}
                  onClick={() => view(n)}
                >
                  {tr(
                    ["روز", "هفته", "ماه", "فهرست"][i],
                    ["Day", "Week", "Month", "Agenda"][i],
                  )}
                </button>
              ))}
              <input
                type="date"
                aria-label={l("date")}
                value={from}
                onChange={(e) => {
                  if (e.target.value) set(e.target.value);
                }}
              />
              <button
                className="primary push"
                onClick={() =>
                  edit("calendar_events", { start_date: from, timezone: zone })
                }
              >
                + {l("calendar_events")}
              </button>
            </div>
            <div className={span === 31 || span === 7 ? "month" : ""}>
              {Array.from({ length }, (_, i) => shift(start, i)).map((d) => {
                const entries = ranges
                  .filter((v) => v.first <= d && v.last >= d)
                  .map((v) => v.e);
                if (span === 90 && !entries.length) return null;
                return (
                  <article
                    key={d}
                    onDragOver={(e) => e.preventDefault()}
                    onDrop={(e) => {
                      e.preventDefault();
                      const r =
                        events[Number(e.dataTransfer.getData("text/plain"))];
                      if (!r) return;
                      if (r.rule_id)
                        edit("recurrence_exceptions", {
                          rule_id: r.rule_id,
                          occurrence_date: r.anchor,
                          exception_type: "move",
                          replacement_date: d,
                        });
                      else
                        edit("calendar_events", {
                          ...r,
                          start_date: d,
                          end_date: r.end_date
                            ? shift(
                                d,
                                (Date.parse(r.end_date) -
                                  Date.parse(r.start_date)) /
                                  86400000,
                              )
                            : null,
                        });
                    }}
                  >
                    <small aria-current={d === from ? "date" : undefined}>
                      {new Date(d + "T12:00Z").toLocaleDateString(
                        prefs.locale === "en" ? "en" : "fa",
                        { weekday: "short", timeZone: "UTC" },
                      )}{" "}
                      · {fmt(d)}
                    </small>
                    {entries.map((r) => (
                      <button
                        draggable
                        key={r.id + r.occurrence_key}
                        onDragStart={(e) =>
                          e.dataTransfer.setData(
                            "text/plain",
                            String(events.indexOf(r)),
                          )
                        }
                        onClick={() =>
                          r.rule_id
                            ? edit("recurrence_exceptions", {
                                rule_id: r.rule_id,
                                occurrence_date: r.anchor,
                                exception_type: "move",
                                replacement_date: d,
                              })
                            : edit("calendar_events", r)
                        }
                      >
                        {r.title} ·{" "}
                        {r.all_day
                          ? l("all_day")
                          : clock(r.start_at_ms) +
                            " – " +
                            clock(r.end_at_ms)}{" "}
                        {r.kind === "exam" &&
                          Math.round(
                            (Date.parse(d) - Date.parse(state.today)) /
                              86400000,
                          ) + "d"}
                      </button>
                    ))}
                  </article>
                );
              })}
            </div>
            <Import accept=".ics" convert={(s) => parseIcs(s, zone)} />
            <button onClick={() => download("calendar.ics", writeIcs(events))}>
              ICS ↓
            </button>
            <Export t="calendar" data={events} />
          </section>
        ),
        calendar_events: null,
        recurrence_rules: <Rules />,
      }}
    />
  );
}
