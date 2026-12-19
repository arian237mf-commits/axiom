import { useState, useEffect } from "react";
import {
  CalendarDays,
  ChevronLeft,
  ChevronRight,
  Play,
  Compass,
  Plus,
  Search,
  CheckCheck,
  BookOpenCheck,
  Clock3,
  ArrowUpRight,
  Activity,
  History,
  Layers3,
} from "lucide-react";
import { useApp, Modal, Field, type Row } from "../app/context";
import { api, catalog } from "../contracts/api";
import { DayLog, ReportTables } from "./Feedback";
import { Summary } from "./Behavior";
import { Records } from "../components/Records";

export const groups = [
  ["dashboard", "today", "focus"],
  [
    "calendar",
    "goals",
    "roadmap",
    "knowledge",
    "study",
    "languages",
    "projects",
    "ideas",
    "resources",
  ],
  ["analytics", "reviews", "recovery", "journal"],
  ["settings"],
];
export function Bar({ busy, routes }: { busy: boolean; routes: string[] }) {
  const { state, run, tr, l, fmt, go, edit, notify } = useApp();
  const [dialog, open] = useState(""),
    [q, set] = useState(""),
    [kind, choose] = useState("tasks"),
    [resolved, inspect] = useState<Row>(),
    [offset, more] = useState(0),
    [hits, show] = useState<Row[]>([]),
    [filters, filter] = useState<Row>({});
  async function resolve(x: Row) {
    const result = await run(
      "resolve_hit",
      { entity: x.entity, id: x.id },
      true,
    );
    if (result)
      inspect({ ...result, entity: x.entity, route: result.route || x.route });
  }
  const start = (d: string) => {
    set("");
    more(0);
    inspect(undefined);
    open(d);
  };
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (
        e.ctrlKey &&
        ["k", "n"].includes(e.key.toLowerCase()) &&
        !document.querySelector("dialog[open]")
      ) {
        e.preventDefault();
        start(e.key.toLowerCase() === "k" ? "search" : "capture");
      }
    };
    const quick = () => start("capture");
    window.addEventListener("keydown", onKey);
    window.addEventListener("quick", quick);
    return () => {
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("quick", quick);
    };
  }, []);
  useEffect(() => {
    let active = true;
    if (!q.trim() || dialog !== "search") {
      show([]);
      return;
    }
    const timer = setTimeout(
      () =>
        api("search", { q, ...filters, offset })
          .then((v) => {
            if (active) show(v);
          })
          .catch(() => notify("SEARCH")),
      160,
    );
    return () => {
      active = false;
      clearTimeout(timer);
    };
  }, [q, dialog, filters, offset, state.revision]);
  return (
    <>
      <button
        className="plain"
        aria-label={tr("بازگشت", "Back")}
        onClick={() => history.back()}
      >
        <History />
      </button>
      <button className="search" onClick={() => start("search")}>
        <Search />
        {tr("جست‌وجو", "Search")}
        <kbd className="push" dir="ltr">
          Ctrl K
        </kbd>
      </button>
      {state.focus && (
        <button className="chosen" onClick={() => go("focus")}>
          <Clock3 />
          {l(state.focus.state)}
        </button>
      )}
      <small className="push">
        <CheckCheck />
        {busy ? "…" : tr("ذخیره محلی", "Local")}
      </small>
      <bdi>{fmt(state.today)}</bdi>
      <button className="primary" onClick={() => start("capture")}>
        <Plus />
        {tr("ثبت سریع", "Capture")}
      </button>
      {dialog && (
        <Modal
          title={
            dialog === "search"
              ? tr("جست‌وجو و فرمان‌ها", "Search & commands")
              : tr("ثبت سریع", "Capture")
          }
          close={() => open("")}
        >
          <form
            onSubmit={async (e) => {
              e.preventDefault();
              if (
                dialog === "capture" &&
                q.trim() &&
                (await run("save", {
                  table: kind,
                  data: { title: q, status: "inbox" },
                }))
              )
                open("");
            }}
          >
            <input
              className="wide"
              autoFocus
              required
              aria-label={l("title")}
              value={q}
              onChange={(e) => {
                set(e.target.value);
                more(0);
                inspect(undefined);
              }}
            />
            {dialog === "capture" ? (
              <footer>
                {["tasks", "ideas"].map((k) => (
                  <button
                    key={k}
                    type="button"
                    className={kind === k ? "chosen" : ""}
                    onClick={() => choose(k)}
                  >
                    {l(k)}
                  </button>
                ))}
                <button className="primary push">{tr("ذخیره", "Save")}</button>
              </footer>
            ) : (
              <>
                <div className="line">
                  {["area", "status", "date"].map((k) => (
                    <Field
                      key={k}
                      name={k}
                      kind={
                        k === "area"
                          ? "@life_areas"
                          : k === "status"
                            ? "text"
                            : "date"
                      }
                      value={filters[k]}
                      onChange={(x) => {
                        filter({ ...filters, [k]: x });
                        more(0);
                        inspect(undefined);
                      }}
                    />
                  ))}
                </div>
                {resolved && (
                  <article>
                    <h3>
                      {l(resolved.entity)} ·{" "}
                      {resolved.record.title ||
                        resolved.record.kind ||
                        resolved.record.id}
                    </h3>
                    {Object.entries(resolved.record)
                      .filter(([, v]) => v != null)
                      .map(([k, v]) => (
                        <p key={k}>
                          {l(k)} · <bdi>{String(v)}</bdi>
                        </p>
                      ))}
                    {resolved.links.map((x: Row) => (
                      <button
                        key={x.entity + x.id}
                        type="button"
                        disabled={!x.available}
                        onClick={() => resolve(x)}
                      >
                        {l(x.entity)} · {x.title || x.id}
                      </button>
                    ))}
                    <button
                      type="button"
                      onClick={() => {
                        open("");
                        go(resolved.route);
                        if (!catalog[resolved.entity].internal)
                          edit(resolved.entity, resolved.record);
                      }}
                    >
                      {tr("رفتن به بخش", "Open section")}
                    </button>
                  </article>
                )}
                {hits.map((r) => (
                  <button
                    key={r.id}
                    type="button"
                    className="result"
                    onClick={async () => {
                      if (catalog[r.entity].internal) {
                        await resolve(r);
                        return;
                      }
                      open("");
                      go(r.route);
                      if (!catalog[r.entity].internal) {
                        const record = await run(
                          "record",
                          { table: r.entity, id: r.id },
                          true,
                        );
                        if (record) edit(r.entity, record);
                      }
                    }}
                  >
                    {l(r.entity)} · {r.title}
                  </button>
                ))}
                {offset > 0 && (
                  <button type="button" onClick={() => more(offset - 80)}>
                    {tr("قبلی", "Previous")}
                  </button>
                )}
                {hits.length === 80 && (
                  <button type="button" onClick={() => more(offset + 80)}>
                    {tr("نتایج بیشتر", "More results")}
                  </button>
                )}
                <div className="line tabs">
                  {routes
                    .filter((k) =>
                      (k + l(k)).toLowerCase().includes(q.toLowerCase()),
                    )
                    .map((k) => (
                      <button
                        type="button"
                        key={k}
                        onClick={() => {
                          go(k);
                          open("");
                        }}
                      >
                        {l(k)}
                      </button>
                    ))}
                </div>
              </>
            )}
          </form>
        </Modal>
      )}
    </>
  );
}
function CompassArt() {
  return (
    <svg aria-hidden className="art" viewBox="0 0 440 256" fill="none">
      {Array.from({ length: 13 }, (_, i) => (
        <path
          key={i}
          d={
            "M -10 " +
            (230 - i * 11) +
            " Q 80 " +
            (150 - i * 12) +
            " 162 " +
            (191 - i * 10) +
            " T 336 " +
            (143 - i * 12) +
            " T 470 " +
            (121 - i * 11)
          }
          stroke="#93fbdf"
          opacity=".1"
        />
      ))}
      <g transform="translate(272,124) rotate(23)">
        {[47, 79, 95, 112].map((r, i) => (
          <circle
            key={r}
            r={r}
            stroke="#a2f6e7"
            opacity={i === 1 ? 0.7 : 0.25}
            strokeDasharray={i === 2 ? "1 5" : "none"}
          />
        ))}
        {Array.from({ length: 48 }, (_, i) => (
          <path
            key={i}
            transform={"rotate(" + i * 7.5 + ")"}
            d={"M0 -81 V-" + (i % 4 ? 86 : 92)}
            stroke="#befff3"
            opacity=".75"
          />
        ))}
        <path d="M0 -76L18 5 0 76 -18 -5Z" fill="#236a71" />
        <path d="M0 -76L18 5 0 0 -18 -5Z" fill="#6ef6d3" />
        <path d="M0 -76V0L-18 -5Z" fill="#edfffa" />
        <path d="M0 0V76L-18 -5Z" fill="#58b8af" />
        <circle r="7" fill="#10364a" stroke="#bbfff0" strokeWidth="3" />
      </g>
    </svg>
  );
}
function completeTargets(distribution?: Row) {
  return (
    distribution &&
    Object.values<Row>(distribution.areas).reduce(
      (total, a) => total + a.target,
      0,
    ) === 10000
  );
}
function Allocation({ distribution, id }: { distribution: Row; id: string }) {
  const { tr } = useApp();
  const area = distribution.areas[id];
  const target = (d?: Row) =>
    completeTargets(d) ? (d?.areas[id]?.target ?? 0) / 100 + "%" : "—";
  return (
    <small>
      {tr("سهم هدف", "Target share")} <bdi>{target(distribution)}</bdi>
      {distribution.adjusted && (
        <>
          {" "}
          · {tr("موقت", "Temporary")} <bdi>{target(distribution.adjusted)}</bdi>
        </>
      )}
      {" · "}
      {tr("سهم ثبت‌شده", "Recorded share")}{" "}
      <bdi>
        {distribution.seconds > 0
          ? (((area?.seconds ?? 0) * 100) / distribution.seconds).toFixed(1) +
            "%"
          : "—"}
      </bdi>
    </small>
  );
}
export function Dashboard() {
  const { state, fa, prefs, run, go, l, tr, fmt } = useApp();
  const [zone, setZone] = useState(
    Intl.DateTimeFormat().resolvedOptions().timeZone,
  );
  const [period, selectPeriod] = useState<"week" | "month">("week");
  const [monthly, setMonthly] = useState<Row>();
  const [record, inspect] = useState<Row>();
  const d = state.dashboard;
  const { busy, notify } = useApp();
  useEffect(() => {
    if (period !== "month") return;
    let active = true;
    api("dashboard", { period: "month" })
      .then((v) => {
        if (active)
          setMonthly({
            revision: state.revision,
            today: state.today,
            report: v.report,
          });
      })
      .catch((e) => {
        if (active) {
          selectPeriod("week");
          notify(e?.code || "DATA");
        }
      });
    return () => {
      active = false;
    };
  }, [period, state.today, state.revision, notify]);
  const showTask = async (id: string) => {
    const row = await run("record", { table: "tasks", id }, true);
    if (row) inspect({ ...row, readRevision: state.revision });
  };
  if (!d) return null;
  const Next = fa ? ChevronLeft : ChevronRight;
  const nav = d.navigation;
  const task = d.tasks.find(
      (t: Row) =>
        !nav.dependencies.some((x: Row) => x.task_id === t.id) &&
        !nav.requirements.some((x: Row) => x.task_id === t.id && !x.ready) &&
        nav.state !== "pause" &&
        (nav.capacity == null || nav.actions.some((x: Row) => x.id === t.id)),
    ),
    r =
      period === "month" &&
      monthly?.revision === state.revision &&
      monthly?.today === state.today
        ? monthly.report
        : d.report,
    fresh = !d.mission;
  const start = async () => {
    if (!state.focus && task) {
      if (
        !(await run("start", {
          task_id: task.id,
          mode: "quick",
          resource_id: task.resource_id,
        }))
      )
        return;
    }
    go(state.focus || task ? "focus" : fresh ? "goals" : "today");
  };
  const widgets: Record<string, React.ReactNode> = {
    priorities: (
      <section>
        <div className="line">
          <Layers3 />
          <h2>{tr("اولویت‌های امروز", "Today’s priorities")}</h2>
          <button
            className="plain push"
            aria-label={l("today")}
            onClick={() => go("today")}
          >
            <Next />
          </button>
        </div>
        {d.tasks.map((t: Row, i: number) => (
          <article key={t.id}>
            <button className="plain" onClick={() => showTask(t.id)}>
              <span className="badge">{i + 1}</span>
              {t.title} · {t.estimated_minutes ?? "—"}′
            </button>
          </article>
        ))}
        {!task && (
          <div className="blank">
            <p>
              {tr(
                "هنوز کاری برای امروز انتخاب نشده است.",
                "No priorities selected today.",
              )}
            </p>
            <button onClick={() => go("today")}>
              <Plus />
              {tr("برنامه‌ریزی امروز", "Plan today")}
            </button>
          </div>
        )}
      </section>
    ),
    events: (
      <section>
        <div className="line">
          <CalendarDays />
          <h2>{tr("هفت روز آینده", "Next seven days")}</h2>
          <button
            className="plain push"
            aria-label={l("calendar")}
            onClick={() => go("calendar")}
          >
            <Next />
          </button>
        </div>
        {d.events.length ? (
          d.events.map((e: Row) => (
            <article key={e.id + e.start_at_ms}>
              <button className="plain" onClick={() => go("calendar")}>
                {e.title} ·{" "}
                {new Date(e.start_at_ms).toLocaleString(
                  fa ? "fa-IR" : "en-GB",
                  { timeZone: prefs.timezone || "UTC" },
                )}
              </button>
            </article>
          ))
        ) : (
          <div className="blank">
            <p>{tr("رویدادی ثبت نشده است.", "No events scheduled.")}</p>
            <button onClick={() => go("calendar")}>
              <Plus />
              {tr("تنظیم تقویم", "Set up calendar")}
            </button>
          </div>
        )}
      </section>
    ),
    areas: (
      <section className="full">
        <div className="line">
          <Activity />
          <h2>{l("areas")}</h2>
          <button className="plain push" onClick={() => go("analytics")}>
            {tr("تحلیل", "Analytics")}
            <ArrowUpRight />
          </button>
        </div>
        {r.distribution.reference_days > 0 &&
          completeTargets(r.distribution) && (
            <small>
              {tr(
                "روزهای فاقد برنامهٔ تاریخی، مقایسه با نخستین نسخهٔ منتشرشده",
                "Days without historical targets compared with the first published version",
              )}{" "}
              · {r.distribution.reference_days}
            </small>
          )}
        {d.areas.length ? (
          d.areas.map((a: Row) => (
            <article key={a.id} className="line">
              <strong>{a.title}</strong>
              <small>
                {tr("پوشش", "Coverage")}{" "}
                {a.topics ? a.studied + "/" + a.topics : "—"}
              </small>
              <small>
                {tr("دارای شاهد", "Assessed")} {a.verified}/{a.topics}
              </small>
              <Allocation distribution={r.distribution} id={a.id} />
              <span className="push">
                {r.distribution.areas[a.id]?.seconds
                  ? Math.round(r.distribution.areas[a.id].seconds / 60) + "′"
                  : "—"}
              </span>
            </article>
          ))
        ) : (
          <p className="empty">
            {tr(
              "پس از انتخاب حوزه‌ها، پوشش و شواهد یادگیری اینجا دیده می‌شوند.",
              "Choose areas to see coverage and evidence here.",
            )}
          </p>
        )}
      </section>
    ),
    week: (
      <section className="full">
        <div className="line">
          <BookOpenCheck />
          <h2>{tr("مرور و خروجی‌ها", "Reviews & outputs")}</h2>
          <button className="push" onClick={() => go("study")}>
            {d.due} {tr("مرور موعددار", "reviews due")}
          </button>
          <button onClick={() => go("reviews")}>
            {r.outputs} {tr("خروجی", "outputs")}
          </button>
        </div>
        {d.deadlines.map((v: Row) => (
          <article key={v.id}>
            <button className="plain" onClick={() => showTask(v.id)}>
              {v.title} · {fmt(v.due_date)}
            </button>
          </article>
        ))}
      </section>
    ),
  };
  return (
    <>
      <section className="hero">
        <CompassArt />
        <div className="heroCopy">
          <div className="line">
            <Compass />{" "}
            {fresh
              ? tr("برنامه سالانه · پیش‌نویس", "Annual plan · Draft")
              : d.phase?.title || d.mission.title}
          </div>
          <h2>
            {state.focus
              ? tr("ادامه تمرکز", "Resume focus")
              : task?.title ||
                d.next?.title ||
                tr("مسیر سالت را ترسیم کن", "Chart your year")}
          </h2>
          <p>
            {task?.next_action ||
              d.next?.why ||
              d.mission?.why ||
              tr(
                "از زمان آزاد و یک هدف شروع کن. برنامه تا تأیید تو پیش‌نویس می‌ماند.",
                "Start with your available time and one goal. You decide when to publish.",
              )}
          </p>
          <button onClick={start}>
            {task || state.focus ? <Play /> : <Next />}
            {state.focus
              ? l("focus")
              : task
                ? tr("شروع ۵ دقیقه", "Start 5 minutes")
                : fresh
                  ? d.draft
                    ? tr("ادامه تنظیمات", "Continue setup")
                    : tr("ساخت برنامه سالانه", "Create annual plan")
                  : l("today")}
          </button>
        </div>
      </section>
      <section>
        <div className="line">
          <h2>{tr("گام پیشنهادی", "Recommended action")}</h2>
          <span className="badge">{l(nav.state)}</span>
          <b>{nav.recommended?.title ?? "—"}</b>
          {nav.recommended && !nav.recommended.review && (
            <button
              disabled={busy}
              onClick={() => showTask(nav.recommended.id)}
            >
              {tr("مشاهده کار", "View task")}
            </button>
          )}
          {nav.recommended &&
            !state.focus &&
            nav.state !== "recovery" &&
            nav.state !== "pause" && (
              <button
                disabled={busy}
                onClick={async () => {
                  if (nav.recommended.review) {
                    go("study");
                    return;
                  }
                  if (
                    await run("start", {
                      task_id: nav.recommended.id,
                      resource_id: nav.recommended.resource_id,
                      mode: "quick",
                    })
                  )
                    go("focus");
                }}
              >
                {nav.recommended.review
                  ? tr("مرور کارت‌ها", "Review cards")
                  : tr("شروع گام پیشنهادی", "Start recommended action")}
              </button>
            )}
          <button
            className="push"
            onClick={() =>
              go(
                nav.state === "recovery"
                  ? "recovery"
                  : nav.recommended?.review
                    ? "study"
                    : "today",
              )
            }
          >
            {tr("بررسی پیشنهاد", "Review suggestion")}
          </button>
        </div>
        {nav.recommended && (
          <p>
            {nav.recommended.reasons.map((k: string) => l(k)).join(" · ")} ·{" "}
            {nav.recommended.estimate}′ / {nav.capacity}′
          </p>
        )}
        <p>
          <small>
            {tr("آخرین فایل پشتیبان", "Latest backup file")} ·{" "}
            {state.last_backup
              ? new Date(
                  Number(state.last_backup.name.split("-")[0]),
                ).toLocaleString(fa ? "fa-IR" : "en", {
                  timeZone: prefs.timezone || "UTC",
                })
              : "—"}
          </small>
        </p>
        {nav.missing.length > 0 && (
          <small>
            {tr("داده کافی نیست", "Insufficient data")} ·{" "}
            {nav.missing.map((k: string) => l(k)).join(" · ")}
          </small>
        )}
        <details>
          <summary>
            {tr("موانع، موعدها و گزینه‌ها", "Blockers, deadlines and options")}{" "}
            · {nav.conflicts?.length ?? 0}
          </summary>
          {nav.goal_prerequisites.map((x: Row) => (
            <p key={x.goal_key + x.prerequisite_key}>
              {tr("پیش‌نیاز راهبردی", "Strategic prerequisite")} · {x.title} →{" "}
              {x.goal_key}
            </p>
          ))}
          {nav.goal_risks.map((x: Row) => (
            <p key={x.id}>
              {x.title} · {x.due_date} ·{" "}
              {x.coverage < 1
                ? tr("شاهد ناکافی", "Incomplete evidence")
                : tr("هدف باز", "Target still open")}
            </p>
          ))}
          {nav.exams.map((x: Row) => (
            <p key={x.occurrence_key}>
              {x.title} · {x.start_date}
            </p>
          ))}
          {nav.requirements.map((x: Row) => (
            <p key={x.task_id + x.node_id}>
              {x.title} · {x.level ?? "—"} / {x.required} ·{" "}
              {x.stale ? tr("شاهد قدیمی", "Older evidence") : x.effective_date}{" "}
              · {x.ready ? l("ready") : l("blocked")}
            </p>
          ))}
          {nav.proposal?.unscheduled
            .slice(0, 25)
            .map(([title, reason]: string[], i: number) => (
              <p key={i}>
                {title} · {l(reason)}
              </p>
            ))}
          {nav.projects.map((x: Row) => (
            <p key={x.id}>
              {x.title} · {x.next_action}
            </p>
          ))}
          <p>{nav.adjustments.map((k: string) => l(k)).join(" · ")}</p>
          <small>
            {tr("مرور باقی‌مانده", "Reviews remaining")} ·{" "}
            {nav.deferred_reviews} · {l("revision")} {nav.revision}
          </small>
        </details>
      </section>
      {fresh && (
        <section className="line setup">
          <b>{tr("راه‌اندازی", "Setup")}</b>
          {["settings", "goals", "knowledge"].map((k, i) => (
            <button key={k} className="plain" onClick={() => go(k)}>
              <span className="badge">{i + 1}</span>
              {
                [
                  tr("زبان و زمان", "Language & time"),
                  tr("هدف و ظرفیت", "Goals & capacity"),
                  tr("ارزیابی اولیه", "Assessment"),
                ][i]
              }
            </button>
          ))}
        </section>
      )}
      {!prefs.timezone && (
        <section className="line">
          <label>
            {tr(
              "پیش از زمان‌بندی، منطقه زمانی را تأیید کنید",
              "Confirm your time zone before scheduling",
            )}
            <input
              value={zone}
              dir="ltr"
              onChange={(e) => setZone(e.target.value)}
              list="zones"
            />
          </label>
          <datalist id="zones">
            {Intl.supportedValuesOf("timeZone").map((z) => (
              <option key={z} value={z} />
            ))}
          </datalist>
          <button
            onClick={() =>
              run("settings", {
                locale: fa ? "fa" : "en",
                ...prefs,
                timezone: zone,
              })
            }
          >
            {tr("تأیید منطقه زمانی", "Confirm time zone")}
          </button>
          <small>
            {tr(
              "تا پیش از تأیید، زمان بر مبنای UTC است.",
              "UTC is used until confirmation.",
            )}
          </small>
        </section>
      )}
      {r.recover && (
        <section>
          <button onClick={() => go("recovery")}>
            {tr(
              "بررسی وقفه یا ثبت‌های جاافتاده",
              "Check for missed logs or a break",
            )}
          </button>
        </section>
      )}
      {record && record.readRevision === state.revision && (
        <Modal title={record.title} close={() => inspect(undefined)}>
          <p>{record.description}</p>
          <p>
            {l("status")} · {l(record.status)} · {l("priority")} ·{" "}
            {record.priority ? l(record.priority) : "—"}
          </p>
          <p>
            {l("due_date")} · {fmt(record.due_date)} {record.due_time}
          </p>
          <p>
            {l("next_action")} · {record.next_action || "—"}
          </p>
          <p>
            {l("estimated_minutes")} · {record.estimated_minutes ?? "—"}
          </p>
          <small>
            <bdi>{record.id}</bdi>
          </small>
          <button onClick={() => go("today")}>{l("today")}</button>
        </Modal>
      )}
      {(!prefs.hide_areas || !prefs.hide_week) && (
        <div className="line">
          <span>{tr("بازهٔ زمان و خروجی‌ها", "Time and output period")}</span>
          <button
            aria-pressed={period === "week"}
            className={period === "week" ? "chosen" : ""}
            onClick={() => selectPeriod("week")}
          >
            {tr("۷ روز", "7 days")}
          </button>
          <button
            aria-pressed={period === "month"}
            className={period === "month" ? "chosen" : ""}
            onClick={() => selectPeriod("month")}
          >
            {tr("۳۰ روز", "30 days")}
          </button>
          <small aria-live="polite">
            {period === "month" && r === d.report
              ? tr("در حال خواندن…", "Loading…")
              : fmt(r.from) + " – " + fmt(r.to)}
          </small>
        </div>
      )}
      <div className="grid widgets">
        {(prefs.reverse_widgets
          ? Object.keys(widgets).reverse()
          : Object.keys(widgets)
        )
          .filter((k) => !prefs["hide_" + k])
          .map((k) => (
            <div
              className={["areas", "week"].includes(k) ? "full" : ""}
              key={k}
            >
              {widgets[k]}
            </div>
          ))}
      </div>
    </>
  );
}
export function Analytics() {
  const { state, run, tr, l } = useApp();
  const [d, set] = useState<Row>({ from: state.report?.from, to: state.today }),
    [data, show] = useState<Row>();
  const r = data?.revision === state.revision ? data?.result : state.report;
  if (!r) return null;
  const max = Math.max(1, ...r.series.flatMap((x: Row) => x.cumulative)),
    colors = ["#bc751c", "#377eb4", "#099e8e"];
  return (
    <>
      <section>
        <div className="line">
          {Object.entries({
            from: "date",
            to: "date",
            area: "@life_areas",
            goal: "@goals",
          }).map(([k, kind]) => (
            <Field
              key={k}
              name={k}
              kind={kind}
              value={d[k]}
              onChange={(x) => set({ ...d, [k]: x })}
            />
          ))}
          <button
            className="primary"
            onClick={async () => {
              const result = await run("report", d, true);
              if (result) show({ result, revision: state.revision });
            }}
          >
            {tr("محاسبه", "Calculate")}
          </button>
        </div>
        <p>
          {r.from} – {r.to} · {r.timezone} · {l("area")}{" "}
          {r.filters?.area || l("all")} · {l("goal")}{" "}
          {r.filters?.goal || l("all")}
        </p>
        <Summary report={r} />
        <DayLog />
      </section>
      <ReportTables r={r} />
      <section>
        <h2>{tr("دقایق تجمعی", "Cumulative minutes")}</h2>
        <div className="line">
          {["baseline", "adjusted", "actual"].map((k, i) => (
            <span key={k} style={{ borderBottom: "4px solid " + colors[i] }}>
              {l(k)}
            </span>
          ))}
        </div>
        <svg
          viewBox="0 0 700 185"
          width="100%"
          role="img"
          aria-label={l("analytics")}
        >
          {colors.map((c, i) => (
            <polyline
              key={c}
              points={r.series
                .map((x: Row, j: number) =>
                  [
                    12 + (j * 673) / Math.max(1, r.series.length - 1),
                    172 - (x.cumulative[i] * 160) / max,
                  ].join(","),
                )
                .join(" ")}
              fill="none"
              stroke={c}
              strokeWidth="3"
            />
          ))}
        </svg>
        <div className="line">
          {r.series.map((x: Row) => (
            <span
              key={x.day}
              title={x.day + " · " + (x.seconds ?? "—")}
              className="heat"
              style={{
                background: x.seconds ? "var(--accent)" : "var(--line)",
                opacity: x.seconds ? Math.min(1, 0.3 + x.seconds / 14400) : 1,
              }}
            />
          ))}
        </div>
        <table>
          <thead>
            <tr>
              {["date", "baseline", "adjusted", "actual", "outputs"].map(
                (k) => (
                  <th key={k}>{l(k)}</th>
                ),
              )}
            </tr>
          </thead>
          <tbody>
            {r.series.map((x: Row) => (
              <tr key={x.day}>
                <td>{x.day}</td>
                <td>{x.base ?? "—"}</td>
                <td>{x.adjusted ?? "—"}</td>
                <td>{x.seconds == null ? "—" : (x.seconds / 60).toFixed(1)}</td>
                <td>{x.outputs ?? "—"}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>
      <section>
        <h2>{tr("سهم هدف و عملکرد", "Target and actual allocation")}</h2>
        {Object.entries<Row>(r.distribution.areas).map(([k, x]) => (
          <article key={k}>
            {x.title || tr("بدون حوزه", "Unassigned")} ·{" "}
            {x.target == null ? "—" : x.target / 100 + "%"} /{" "}
            {r.distribution.seconds
              ? ((x.seconds * 100) / r.distribution.seconds).toFixed(1) + "%"
              : "—"}
            {r.distribution.adjusted && (
              <small>
                {" "}
                · {tr("موقت", "Temporary")}{" "}
                {(r.distribution.adjusted.areas[k]?.target ?? 0) / 100}%{" "}
              </small>
            )}
            <progress value={x.seconds} max={r.distribution.seconds || 1} />
          </article>
        ))}
        <p>
          {tr(
            "اختلاف توزیع برابر نصف مجموع قدرمطلق فاصله سهم‌ها است.",
            "Drift is half the sum of absolute share differences.",
          )}
        </p>
        <details>
          <summary>
            {tr(
              "تغییر امتیاز در ارزیابی‌های هم‌شرط",
              "Score changes under matching conditions",
            )}
          </summary>
          {r.trends?.map((t: Row) => (
            <p key={t.id}>
              {t.scope} · {t.assessed_date} · {t.rubric} · {t.conditions} ·{" "}
              <meter
                min={0}
                max={1}
                value={t.fraction}
                aria-label={t.scope + " " + t.assessed_date}
              />{" "}
              {t.raw_score}/{t.max_score} · Δ{" "}
              {t.previous == null
                ? "—"
                : ((t.fraction - t.previous) * 100).toFixed(1) + " pp"}
            </p>
          ))}
        </details>
        <details>
          <summary>
            {tr(
              "مقایسه اندازه‌گیری‌ها در داده و واحد یکسان",
              "Measurements by dataset and unit",
            )}
          </summary>
          {r.measurements?.map((x: Row) => (
            <p key={x.id}>
              {x.title} · {x.experiment} · {x.dataset_ref} · {x.model_version} ·{" "}
              {x.metric_name} {x.value} {x.unit} · Δ{" "}
              {x.previous == null ? "—" : (x.value - x.previous).toFixed(3)} ·{" "}
              {x.evidence_ref}
            </p>
          ))}
        </details>
        <h3>{tr("شواهد کل محیط در بازه", "Workspace evidence in range")}</h3>
        <p>
          {tr("برنامه‌های بازگشت پذیرفته‌شده", "Accepted recoveries")} ·{" "}
          {r.recovery_count ?? "—"}
        </p>
        <details>
          <summary>
            {tr("یادآوری و دفعات دیرکرد", "Recall and late attempts")}
          </summary>
          {r.recall.length === 0
            ? "—"
            : r.recall.map((x: Row) => (
                <p key={x.outcome}>
                  {l(x.outcome)} · {x.attempts} · {x.late ?? "—"}
                </p>
              ))}
        </details>
        <details>
          <summary>{tr("نتایج پژوهش", "Research observations")}</summary>
          {r.research.length === 0
            ? "—"
            : r.research.map((x: Row) => (
                <p key={x.id + x.outcome}>
                  {x.title} · {l(x.outcome)} · {x.raw_score ?? "—"} /{" "}
                  {x.max_score ?? "—"}
                </p>
              ))}
        </details>
        <details>
          <summary>
            {tr(
              "ارزیابی‌های هم‌دامنه و معیار",
              "Assessments by scope and rubric",
            )}
          </summary>
          {r.assessments.length === 0
            ? "—"
            : r.assessments.map((x: Row, i: number) => (
                <p key={i}>
                  {x.assessed_date} · {x.scope || "—"} · {x.type} · {x.rubric} ·{" "}
                  {l(x.result)} · {x.raw_score ?? "—"} / {x.max_score ?? "—"}
                </p>
              ))}
        </details>

        {!r.filtered && (
          <>
            <p>
              {tr(
                "شناسه‌ها و سهم‌ها را در سهم موقت کپی کنید. جمع باید ۱۰۰۰۰ باشد.",
                "Copy these area IDs and shares into a temporary allocation. The sum must equal 10,000.",
              )}
            </p>
            <pre dir="ltr">
              {JSON.stringify(
                Object.fromEntries(
                  Object.entries<Row>(r.distribution.areas)
                    .filter(([k]) => k)
                    .map(([k, x]) => [k, x.target]),
                ),
                null,
                2,
              )}
            </pre>
            <Records t="allocation_exceptions" />
          </>
        )}
      </section>
    </>
  );
}
