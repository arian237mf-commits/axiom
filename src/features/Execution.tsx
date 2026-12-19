import { periodStart } from "../contracts/period";
import { useState, useEffect } from "react";
import { Field, useApp, type Row } from "../app/context";
import { Tabs, Import, Export } from "../components/Tools";
import { Records } from "../components/Records";
import { download } from "../components/Files";
import { SeriesTools, HabitDay } from "./SeriesTools";
import { parseCalendar, parseIcs, writeIcs } from "../contracts/ics";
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
          {title} ·{" "}
          {(
            {
              future_occurrence: tr(
                "موعد تکرار هنوز نرسیده",
                "Occurrence is on a later date",
              ),
              deadline: tr(
                "موعد یا بازهٔ قطعی قابل رعایت نیست",
                "Cannot fit before the deadline",
              ),
              capacity: tr("ظرفیت آزاد نیست", "No capacity remains"),
              split: tr(
                "بازه کافی نیست؛ تقسیم یا تعویق را بررسی کنید",
                "No fitting window. Consider splitting or deferring.",
              ),
            } as Row
          )[k] || l(k)}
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
      {recover && p && (
        <button
          onClick={() => {
            change({});
            show(undefined);
          }}
        >
          {tr("لغو پیشنهاد بازگشت", "Cancel recovery preview")}
        </button>
      )}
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
function Workload({ id }: { id: string }) {
  const { run, tr, state } = useApp();
  const [open, toggle] = useState(false),
    [value, update] = useState<Row>();
  useEffect(() => {
    let live = true;
    if (open)
      void run("workload", { id }, true).then((v) => {
        if (live) update(v);
      });
    return () => {
      live = false;
    };
  }, [open, id, state.revision]);
  return (
    <details onToggle={(e) => toggle(e.currentTarget.open)}>
      <summary>
        {tr("برآورد و زمان ثبت‌شده", "Estimates and logged time")}
      </summary>
      {open && value && (
        <>
          <p>
            {tr("برآورد اولیه", "Original estimate")} · {value.original ?? "—"}
            ′　{tr("باقیمانده", "Remaining")} · {value.remaining ?? "—"}′
          </p>
          <p>
            {tr(
              "زمان ثبت‌شده برای همین کار (ثانیه)",
              "Time logged directly to this task (seconds)",
            )}{" "}
            · {value.actual.seconds ?? "—"}
          </p>
          {value.split && (
            <button
              onClick={async () => {
                if (
                  await confirm(
                    tr(
                      "این بخش به کار اصلی برگردد و رزروهای پیشین بازیابی شوند؟",
                      "Recombine this part with the original task and restore previous reservations?",
                    ),
                  )
                )
                  await run("undo_split", { id });
              }}
            >
              {tr("واگرد تقسیم", "Undo split")}
            </button>
          )}
        </>
      )}
    </details>
  );
}
export function TaskList() {
  const { tr, state, run, edit, l, rows, go } = useApp();
  const [ids, pick] = useState<string[]>([]),
    [undo, remember] = useState<string[]>([]),
    [priority, rank] = useState("normal");
  async function apply(action: string, selected = ids, minutes?: number) {
    if (
      action === "cancel" &&
      !(await confirm(
        tr("کارهای انتخابی لغو شوند؟", "Cancel the selected tasks?"),
      ))
    )
      return;
    const changes = await run("change_tasks", {
      ids: selected,
      minutes,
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
            <Workload id={r.id} />
            <div className="line">
              {["todo", "in_progress"].includes(r.status) &&
                r.estimated_minutes > 1 && (
                  <button
                    onClick={() => {
                      const n = Number(
                        prompt(
                          tr(
                            "چند دقیقه از کار انجام شد؟ این مقدار فقط از زمان باقیمانده کم می‌شود.",
                            "Completed minutes to subtract from remaining work. No study time will be logged.",
                          ),
                        ),
                      );
                      if (Number.isInteger(n) && n > 0)
                        void apply("partial", [r.id], n);
                    }}
                  >
                    {tr("انجام بخشی از کار", "Partial completion")}
                  </button>
                )}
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
        custom={(r) => (
          <>
            {" "}
            <SeriesTools key={r.revision} rule={r} />{" "}
            {r.task_id && !r.paused && (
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
            )}
          </>
        )}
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
            <HabitDay />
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
  const { state, tr, fmt, run, l, edit, prefs, notify } = useApp();
  const [from, set] = useState(state.today),
    [span, view] = useState(7),
    [events, show] = useState<Row[]>([]);
  const zone = prefs.timezone || "UTC";
  const [resize, setResize] = useState<{
    key: string;
    y: number;
    delta: number;
  }>();
  const [replan, setReplan] = useState<string>();
  function modify(r: Row, target?: string, delta = 0) {
    const localDate = (ms: number) =>
      new Intl.DateTimeFormat("sv-SE", { timeZone: r.timezone }).format(ms);
    const anchor = localDate(r.start_at_ms);
    const moved = target
      ? shift(
          anchor,
          (Date.parse(target) - Date.parse(formatDay.format(r.start_at_ms))) /
            86400000,
        )
      : anchor;
    const endMinute = r.all_day
      ? 0
      : Number(r.end.slice(0, 2)) * 60 + Number(r.end.slice(3)) + delta;
    const extra = r.all_day ? delta / 15 : Math.floor(endMinute / 1440);
    const minute = ((endMinute % 1440) + 1440) % 1440;
    const end = r.all_day
      ? null
      : String(Math.floor(minute / 60)).padStart(2, "0") +
        ":" +
        String(minute % 60).padStart(2, "0");
    if (r.rule_id) {
      const span =
        (Date.parse(localDate(r.end_at_ms)) - Date.parse(anchor)) / 86400000 +
        extra;
      if (span < Number(!!r.all_day) || span > 366)
        return notify(tr("پایان نامعتبر است", "Invalid end date"));
      edit("recurrence_exceptions", {
        id: r.exception_id,
        rule_id: r.rule_id,
        occurrence_date: r.anchor,
        exception_type: "move",
        replacement_date: moved,
        span_days: span,
        start: r.start,
        end,
      });
    } else
      edit("calendar_events", {
        ...r,
        start_date: moved,
        end_date: shift(
          moved,
          (Date.parse(localDate(r.end_at_ms)) - Date.parse(anchor)) / 86400000 +
            extra,
        ),
        end,
      });
  }
  async function exportCalendar(ics: boolean) {
    const doc = await run("calendar_archive", {}, true);
    if (!doc) return;
    try {
      download(
        ics ? "calendar.ics" : "calendar.axiom.json",
        ics ? writeIcs(doc.entries) : JSON.stringify(doc, null, 2),
      );
    } catch (e) {
      notify(String(e));
    }
  }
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
                      const key = e.dataTransfer.getData("text/plain");
                      const r = events.find(
                        (v) => v.id + ":" + v.occurrence_key === key,
                      );
                      if (r) modify(r, d);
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
                      <div key={r.id + r.occurrence_key}>
                        <button
                          draggable
                          key={r.id + r.occurrence_key}
                          onDragStart={(e) =>
                            e.dataTransfer.setData(
                              "text/plain",
                              r.id + ":" + r.occurrence_key,
                            )
                          }
                          onClick={() => modify(r)}
                        >
                          {r.overlap && (
                            <strong>{tr("تداخل", "Overlap")} · </strong>
                          )}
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
                        {
                          <button
                            style={{ touchAction: "none", cursor: "ns-resize" }}
                            title={tr(
                              "برای تغییر پایان بکشید",
                              "Drag to resize end",
                            )}
                            onPointerDown={(e) => {
                              e.currentTarget.setPointerCapture(e.pointerId);
                              setResize({
                                key: r.id + r.occurrence_key,
                                y: e.clientY,
                                delta: 0,
                              });
                            }}
                            onPointerMove={(e) => {
                              if (
                                resize &&
                                e.currentTarget.hasPointerCapture(e.pointerId)
                              )
                                setResize({
                                  ...resize,
                                  delta:
                                    Math.round((e.clientY - resize.y) / 12) *
                                    15,
                                });
                            }}
                            onPointerCancel={() => setResize(undefined)}
                            onPointerUp={(e) => {
                              if (
                                resize &&
                                e.currentTarget.hasPointerCapture(e.pointerId)
                              ) {
                                const delta =
                                  Math.round((e.clientY - resize.y) / 12) * 15;
                                setResize(undefined);
                                if (delta) modify(r, undefined, delta);
                              }
                            }}
                            onClick={(e) => {
                              if (e.detail === 0) modify(r);
                            }}
                          >
                            ↕{" "}
                            {resize && resize.key === r.id + r.occurrence_key
                              ? r.all_day
                                ? resize.delta / 15 + "d"
                                : resize.delta + "′"
                              : l("end")}
                          </button>
                        }
                        {r.conflicting_work?.length > 0 && (
                          <button
                            className="danger"
                            onClick={() => setReplan(d)}
                          >
                            {tr("بازبرنامه‌ریزی", "Replan")} ·{" "}
                            {r.conflicting_work.join(" · ")}
                          </button>
                        )}
                      </div>
                    ))}
                  </article>
                );
              })}
            </div>
            {replan && (
              <section>
                <button onClick={() => setReplan(undefined)}>
                  {tr("بستن", "Close")}
                </button>
                <Planner date={replan} key={replan} />
              </section>
            )}
            <p>
              {tr(
                "روزانه، هفتگی، روزهای انتخابی و ماهانه. برای نگهداری تمام جزئیات از JSON استفاده کنید.",
                "Daily, weekly, selected weekdays and monthly. Use JSON to retain all fields.",
              )}
            </p>
            <Import accept=".json" convert={parseCalendar} />
            <button onClick={() => exportCalendar(false)}>AXIOM JSON ↓</button>
            <Import accept=".ics" convert={(s) => parseIcs(s, zone)} />
            <button onClick={() => exportCalendar(true)}>ICS ↓</button>
            <Export t="calendar" data={events} />
          </section>
        ),
        calendar_events: null,
        recurrence_rules: <Rules />,
      }}
    />
  );
}
