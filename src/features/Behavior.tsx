import { useState, useEffect } from "react";
import { useApp, Field, type Row } from "../app/context";
import { Records } from "../components/Records";
import { Planner, TaskList, shift } from "./Execution";
import { Export } from "../components/Tools";
import { periodStart } from "../contracts/period";
import { printableReview } from "../contracts/review";
import { download } from "../components/Files";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { SessionTools } from "./Academic";
export function Timer() {
  const { state, run, tr, l, edit, rows, notify } = useApp(),
    focus = state.focus;
  const [cfg, set] = useState<Row>({ mode: "quick" }),
    [elapsed, draw] = useState(0),
    [outcome, out] = useState(""),
    [checkpoint, updateCheckpoint] = useState<Row>({}),
    [done, mark] = useState<string[]>([]),
    [full, expand] = useState(false);
  useEffect(() => {
    const start = performance.now();
    draw(0);
    if (focus?.state !== "running") return;
    const h = setInterval(
      () => draw(Math.floor((performance.now() - start) / 1000)),
      500,
    );
    return () => clearInterval(h);
  }, [focus?.heartbeat_at_ms, focus?.state]);
  useEffect(() => {
    const w = getCurrentWindowSafe();
    const close = () => {
      if (full) {
        void w?.setFullscreen(false);
        expand(false);
      }
    };
    const key = (e: KeyboardEvent) => {
      if (e.key === "Escape") close();
    };
    window.addEventListener("keydown", key);
    return () => {
      window.removeEventListener("keydown", key);
      if (full) void w?.setFullscreen(false);
    };
  }, [full]);
  function getCurrentWindowSafe() {
    try {
      return getCurrentWindow();
    } catch {
      return null;
    }
  }
  useEffect(() => {
    out("");
    updateCheckpoint({});
    mark([]);
  }, [focus?.id]);
  async function finish(complete: boolean) {
    if (!focus) return;
    if (
      await run("finish", {
        id: focus.id,
        outcome,
        complete,
        ...checkpoint,
        checklist: done.length ? done.join(",") : null,
      })
    ) {
      out("");
      updateCheckpoint({});
      mark([]);
    }
  }
  const task = rows("tasks").find(
    (r) => r.id === (focus?.task_id || cfg.task_id),
  );
  const duration = focus ? focus.confirmed_seconds + elapsed : 0;
  const seconds = focus?.limit_seconds
    ? Math.max(0, focus.limit_seconds - duration)
    : duration;
  const display = [
    Math.floor(seconds / 3600),
    Math.floor((seconds % 3600) / 60),
    seconds % 60,
  ]
    .map((x) => String(x).padStart(2, "0"))
    .join(":");
  return (
    <section className={"focus " + (full ? "fullFocus" : "")}>
      <div className="line">
        <h2>{task?.title || l(focus?.mode || "focus")}</h2>
        <button className="push" onClick={() => edit("ideas")}>
          + {l("ideas")}
        </button>
        <button
          onClick={async () => {
            const w = getCurrentWindowSafe();
            if (w) await w.setFullscreen(!full);
            expand(!full);
          }}
        >
          {full ? "Esc" : tr("تمام‌صفحه", "Fullscreen")}
        </button>
      </div>
      <p>{task?.next_action}</p>
      {task?.resource_id &&
        rows("resources").find((x) => x.id === task.resource_id)?.uri && (
          <button
            onClick={async () => {
              if (
                await confirm(tr("باز کردن نشانی منبع؟", "Open resource URL?"))
              )
                invoke("resource", {
                  id: task.resource_id,
                  action: "url",
                  revision: state.revision,
                }).catch(() => notify("URL"));
            }}
          >
            {l("resources")}
          </button>
        )}
      {focus ? (
        <>
          <strong className="digits" dir="ltr">
            {display}
          </strong>
          <p>{l(focus.state)}</p>
          {focus.unconfirmed_seconds > 0 ? (
            <p className="danger">
              {tr(
                "زمان تأییدنشده، برای ادامه مقدار کل را اصلاح کنید",
                "Uncertain interval. Correct total seconds to continue.",
              )}{" "}
              · {focus.unconfirmed_seconds}s
            </p>
          ) : (
            <>
              <Field name="outcome" value={outcome} onChange={out} />
              <details>
                <summary>
                  {tr(
                    "ثبت نقطه ادامه و چک‌لیست اختیاری",
                    "Resume checkpoint and optional checklist",
                  )}
                </summary>
                <Field
                  name="continuation"
                  kind="continue|paused|finished"
                  value={checkpoint.continuation ?? "continue"}
                  onChange={(v) =>
                    updateCheckpoint({ ...checkpoint, continuation: v })
                  }
                />
                {["bookmark", "next_action"].map((key) => (
                  <Field
                    key={key}
                    name={key}
                    value={checkpoint[key]}
                    onChange={(v) =>
                      updateCheckpoint({ ...checkpoint, [key]: v })
                    }
                  />
                ))}
                {[
                  ["prerequisite", "پیش‌نیاز", "Prerequisite"],
                  ["concept", "مفهوم", "Concept"],
                  ["example", "مثال", "Example"],
                  ["independent", "تمرین مستقل", "Independent practice"],
                  ["summary", "خلاصه", "Summary"],
                ].map(([key, fa, en]) => (
                  <label key={key}>
                    <input
                      type="checkbox"
                      checked={done.includes(key)}
                      onChange={(e) =>
                        mark(
                          e.target.checked
                            ? [...done, key]
                            : done.filter((k) => k !== key),
                        )
                      }
                    />
                    {tr(fa, en)}
                  </label>
                ))}
              </details>
            </>
          )}
          <div className="line">
            {!focus.unconfirmed_seconds && (
              <>
                <button
                  onClick={() =>
                    run(focus.state === "running" ? "pause" : "resume", {
                      id: focus.id,
                    })
                  }
                >
                  {focus.state === "running"
                    ? tr("مکث", "Pause")
                    : tr("ادامه", "Resume")}
                </button>
                <button className="primary" onClick={() => finish(false)}>
                  {tr("پایان جلسه", "Finish")}
                </button>
                {task && (
                  <button onClick={() => finish(true)}>
                    {tr("پایان و تکمیل کار", "Finish and complete task")}
                  </button>
                )}
              </>
            )}
            <button
              onClick={() => {
                const val = prompt(l("duration_seconds"), String(duration));
                if (val !== null)
                  void run("correct", { id: focus.id, seconds: Number(val) });
              }}
            >
              {tr("اصلاح زمان", "Correct time")}
            </button>
            <button
              onClick={async () =>
                (await confirm(
                  tr("جلسه کنار گذاشته شود؟", "Discard session?"),
                )) && run("discard", { id: focus.id })
              }
            >
              {tr("کنار گذاشتن", "Discard")}
            </button>
          </div>
        </>
      ) : (
        <>
          <div className="form">
            {Object.entries({
              mode: "quick|pomodoro|free|break",
              task_id: "@tasks",
              project_id: "@projects",
              language_id: "@languages",
              skill_id: "@language_skills",
              area_id: "@life_areas",
              node_id: "@knowledge_nodes",
              resource_id: "@resources",
            }).map(([k, v]) => (
              <Field
                key={k}
                name={k}
                kind={v}
                value={cfg[k]}
                onChange={(x) => set({ ...cfg, [k]: x })}
              />
            ))}
          </div>
          <button className="primary" onClick={() => run("start", cfg)}>
            {tr("شروع تمرکز", "Start focus")}
          </button>
        </>
      )}
    </section>
  );
}
export function Focus() {
  return (
    <>
      <Timer />
      <Records
        t="study_sessions"
        custom={(row) => <SessionTools row={row} />}
      />
    </>
  );
}
export function Summary({ report: r }: { report: Row }) {
  const { tr, l, run, state } = useApp();
  if (!r) return null;
  const d = r.distribution,
    c = r.consistency,
    x = r.completion;
  return (
    <>
      <p>
        {r.from} – {r.to}
      </p>
      <div className="grid">
        {[
          [
            tr("دقیقه ثبت‌شده", "Recorded minutes"),
            d.seconds ? +(d.seconds / 60).toFixed(1) : "—",
          ],
          [tr("خروجی", "Outputs"), r.outputs],
          [
            tr(
              "روزهای دارای فعالیت از روزهای برنامه‌دار",
              "Active / planned days",
            ),
            c.planned ? c.met + " / " + c.planned : "—",
          ],
          [tr("روزهای نامعلوم", "Unlogged days"), c.unknown],
          [
            tr("تکمیل از سررسید", "Completed / committed due"),
            x.due ? x.done + " / " + x.due : "—",
          ],
          [tr("مرور", "Reviews"), r.review_count],
          [
            tr("اختلاف توزیع", "Distribution drift"),
            d.status === "measured"
              ? (d.drift * 100).toFixed(1) + "%"
              : l(d.status),
          ],
        ].map(([k, v]) => (
          <div key={k}>
            <small>{k}</small>
            <strong>{v}</strong>
          </div>
        ))}
      </div>
      {r.filtered && (
        <p>
          {tr(
            "فیلتر فقط بر زمان و خروجی‌های ثبت‌شده اثر می‌گذارد. برنامه، تکمیل، مرور و سررسیدها مربوط به کل محیط‌اند.",
            "The filter applies to time and outputs. Plans, completions, reviews and deadlines cover the whole workspace.",
          )}
        </p>
      )}
      {r.distribution?.reference_days > 0 && (
        <p>
          {tr(
            "روزهای فاقد برنامهٔ تاریخی، مقایسه با نخستین نسخهٔ منتشرشده",
            "Days without historical targets compared with the first published version",
          )}{" "}
          · {r.distribution.reference_days}
        </p>
      )}
      {r.distribution?.adjusted && (
        <p>
          {tr("اختلاف با سهم موقت", "Drift with temporary allocation")} ·{" "}
          {r.distribution.adjusted.status === "measured"
            ? (100 * r.distribution.adjusted.drift).toFixed(1) + "%"
            : l(r.distribution.adjusted.status)}
        </p>
      )}
      {state.route === "analytics" &&
        r.to === state.today &&
        (r.comparison?.recommend || r.comparison?.dismissed) && (
          <button
            onClick={() =>
              run("dismiss_drift", {
                period: r.comparison.period,
                restore: r.comparison.dismissed,
              })
            }
          >
            {r.comparison.dismissed
              ? tr("بازگردانی پیشنهاد", "Restore recommendation")
              : tr("رد پیشنهاد برای این بازه", "Dismiss for this period")}
          </button>
        )}
      {r.comparison && (
        <details open={r.comparison.recommend}>
          <summary>
            {tr(
              "دو بازه کامل تا پایان دیروز یا بازه انتخابی",
              "Two complete periods ending by the selected date",
            )}
          </summary>
          {r.comparison.windows.map((w: Row) => (
            <p key={w.from}>
              <bdi>
                {w.from} – {w.to}
              </bdi>{" "}
              · {Math.round(w.seconds / 60)}′ · {w.days} {tr("روز", "days")} ·{" "}
              {w.status === "measured"
                ? (w.drift * 100).toFixed(1) + "%"
                : l(w.status)}{" "}
              {w.exception
                ? tr("· وقفه یا استثنا", "· break or exception")
                : w.info
                  ? tr("· اختلاف سهم‌ها", "· allocation difference")
                  : ""}
            </p>
          ))}
          {r.comparison.recommend && (
            <p>
              {tr(
                "در هر دو بازه اختلاف توزیع دست‌کم",
                "Distribution drift in both periods reached at least",
              )}{" "}
              {r.comparison.threshold}%.{" "}
              {tr(
                "در مرور بعدی سهم‌ها و زمان واقعی را مقایسه کنید.",
                "Compare planned shares with logged time at your next review.",
              )}
            </p>
          )}
        </details>
      )}
      {r.deadlines.map((x: Row, i: number) => (
        <small key={i}>
          {x.title} · {x.due_date}
        </small>
      ))}
    </>
  );
}
export function Reviews() {
  const { state, run, tr, l, go, fa } = useApp();
  const [d, set] = useState<Row>({
    kind: "weekly",
    from: periodStart(state.today, "weekly", state.settings),
    to: state.today,
  });
  const [preview, show] = useState<Row>();
  return (
    <>
      <section>
        <div className="form">
          {Object.entries({
            kind: "daily|weekly|monthly|quarterly|annual",
            from: "date",
            to: "date",
            notes: "text",
            decisions: "text",
            next_action: "text",
            next_date: "date",
          }).map(([k, kind]) => (
            <Field
              key={k}
              name={k}
              kind={kind}
              value={d[k]}
              onChange={(v) => {
                const cfg = { ...d, [k]: v };
                if ((k === "kind" || k === "to") && cfg.to)
                  cfg.from = periodStart(cfg.to, cfg.kind, state.settings);
                set(cfg);
                show(undefined);
              }}
            />
          ))}
        </div>
        <button
          onClick={async () => show(await run("review_summary", d, true))}
        >
          {l("preview")}
        </button>
        {preview && (
          <>
            <Summary report={preview} />
            {preview.risks.map((x: Row) => (
              <p key={x.id}>
                {x.title} · {x.due_date} ·{" "}
                {x.coverage < 1
                  ? tr("شواهد ناکافی", "Incomplete evidence")
                  : tr("هدف هنوز محقق نشده", "Target outstanding")}
              </p>
            ))}
            {preview.unresolved.map((x: Row) => (
              <p key={x.id}>
                {tr("تعهد باز", "Open commitment")} · {x.title} · {x.due_date}
              </p>
            ))}
            <details>
              <summary>
                {tr("پیشنهاد برای هفته بعد", "Propose next week")}
              </summary>
              <Planner
                weekly
                date={shift(
                  periodStart(state.today, "weekly", state.settings),
                  7,
                )}
              />
            </details>
            {d.next_action && (
              <label>
                <input
                  type="checkbox"
                  checked={!!d.create_followup}
                  onChange={(e) =>
                    set({ ...d, create_followup: e.target.checked })
                  }
                />
                {tr(
                  "ایجاد کار پیگیری هم‌زمان با ثبت",
                  "Create a follow-up task when saving",
                )}{" "}
                · {d.next_action}
              </label>
            )}
            <div className="line">
              <button
                className="primary"
                onClick={async () => {
                  if (await run("record_review", d)) show(undefined);
                }}
              >
                {tr("ثبت نسخه", "Save snapshot")}
              </button>
              <button
                onClick={() => run("record_review", { ...d, skip: true })}
              >
                {tr("رد کردن", "Skip")}
              </button>
              <button onClick={() => go("goals")}>{l("goals")}</button>
              <button onClick={() => go("today")}>{l("today")}</button>
            </div>
          </>
        )}
      </section>
      <Records
        t="periodic_reviews"
        custom={(r) => (
          <>
            <Summary report={JSON.parse(r.snapshot_json)} />
            {JSON.parse(r.snapshot_json).unresolved?.map((x: Row) => (
              <p key={x.id}>
                {tr("تعهد باز", "Open commitment")} · {x.title} · {x.due_date}
              </p>
            ))}
            <button
              onClick={() => download("review.html", printableReview(r, fa))}
            >
              {tr("نسخه چاپی", "Print version")} · HTML ↓
            </button>
            <button
              onClick={() =>
                download(
                  "review.md",
                  "# " +
                    r.kind +
                    " · " +
                    r.range_start +
                    " – " +
                    r.range_end +
                    "\n\n" +
                    [r.notes, r.decisions, r.next_action].join("\n\n") +
                    "\n\n" +
                    r.snapshot_json,
                )
              }
            >
              Markdown ↓
            </button>
          </>
        )}
      />
    </>
  );
}
export function Recovery() {
  const { state, tr, rows, go, run } = useApp();
  const last = state.navigation?.previous;
  const step = state.navigation?.restart_step;
  return (
    <>
      <section>
        <h2>{tr("بازگشت آرام", "Return at your own pace")}</h2>
        {state.report?.recover && (
          <p>
            {tr(
              "آیا فعالیتی ثبت نشده یا وقفه داشته‌اید؟",
              "Missing logs or a break?",
            )}
          </p>
        )}
        <p>
          {last?.title} · {last?.bookmark} · {last?.next_action}
        </p>
        {step && (
          <p>
            {tr("گام کوچک", "Small restart")} · {step.title} · 5′
          </p>
        )}
        {state.focus ? (
          <button onClick={() => go("focus")}>
            {tr("بازگشت به تمرکز", "Return to focus")}
          </button>
        ) : (
          state.navigation?.state !== "pause" && (
            <>
              {step && (
                <button
                  onClick={async () => {
                    if (
                      await run("start", {
                        mode: "quick",
                        task_id: step.task_id,
                        resource_id: step.resource_id,
                      })
                    )
                      go("focus");
                  }}
                >
                  {tr("شروع پنج دقیقه", "Start five minutes")}
                </button>
              )}
              {last?.id && (
                <button
                  onClick={async () => {
                    if (
                      await run("start", {
                        mode: "quick",
                        resource_id: last.resource_id,
                        node_id: last.node_id,
                      })
                    )
                      go("focus");
                  }}
                >
                  {tr("ادامه از آخرین نقطه", "Continue from last checkpoint")}
                </button>
              )}
            </>
          )
        )}
      </section>
      <Records t="interruptions" />
      <Planner recover />
      <section>
        <h2>{tr("تاریخچه بازگشت", "Recovery history")}</h2>
        {state.recoveries?.map((r: Row) => (
          <p key={r.id}>
            {r.day} · {r.changes} {tr("تغییر", "changes")} · {r.completed ?? 0}/
            {r.committed} {tr("کار تکمیل شده", "tasks complete")}
          </p>
        ))}
      </section>
      <TaskList />
      <Export t="recovery" data={rows("recovery_runs")} />
    </>
  );
}
