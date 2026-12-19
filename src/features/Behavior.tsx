import { useState, useEffect } from "react";
import { useApp, Field, type Row } from "../app/context";
import { Records } from "../components/Records";
import { Planner, TaskList } from "./Execution";
import { Export } from "../components/Tools";
import { periodStart } from "../contracts/period";
import { reviewMarkdown, printableReview } from "../contracts/review";
import { download } from "../components/Files";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { DecisionSupport, DayLog, Handoff } from "./Feedback";
import { FileLinks, SessionTools } from "./Academic";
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
            d.seconds || r.totals?.actual_seconds === 0
              ? +(d.seconds / 60).toFixed(1)
              : "—",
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
            "هر رکورد مرتبط یک‌بار شمرده می‌شود. اختلاف سهم به دادهٔ همهٔ حوزه‌ها نیاز دارد.",
            "The filter includes linked records once. Allocation drift needs all areas and is unavailable in a subset.",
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
  const [savedDraft, markDraft] = useState(false);
  function resume(form: Row) {
    set(form);
    show(undefined);
    markDraft(false);
    window.scrollTo({ top: 0 });
  }
  async function save(skip: boolean) {
    if (
      await run("record_review", {
        ...d,
        skip,
        source_revision: preview?.source_revision,
      })
    ) {
      set({ kind: d.kind, from: d.from, to: d.to });
      show(undefined);
      markDraft(false);
    }
  }
  return (
    <>
      <section>
        <div className="form">
          {Object.entries({
            kind: "daily|weekly|monthly|quarterly|annual",
            from: "date",
            to: "date",
            ...(d.kind === "daily" ? {} : { notes: "text", obstacles: "text" }),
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
                if (["kind", "from", "to"].includes(k)) {
                  delete cfg.previous_id;
                  delete cfg.followup_id;
                }
                set(cfg);
                markDraft(false);
                show(undefined);
              }}
            />
          ))}
        </div>
        <details>
          <summary>{tr("دامنهٔ گزارش", "Report scope")}</summary>
          {["area", "goal"].map((k) => (
            <Field
              key={k}
              name={k}
              kind={k === "area" ? "@life_areas" : "@goals"}
              value={d[k]}
              onChange={(v) => {
                set({ ...d, [k]: v, previous_id: null, followup_id: null });
                show(undefined);
                markDraft(false);
              }}
            />
          ))}
        </details>
        {d.kind === "daily" && (
          <details>
            <summary>{tr("جزئیات اختیاری", "Optional details")}</summary>
            {["notes", "obstacles"].map((k) => (
              <Field
                key={k}
                name={k}
                value={d[k]}
                onChange={(v) => set({ ...d, [k]: v })}
              />
            ))}
          </details>
        )}
        <button
          onClick={async () => {
            if (await run("review_draft", d)) {
              markDraft(true);
              show(undefined);
            }
          }}
        >
          {tr("ذخیرهٔ پیش‌نویس", "Save draft")}
        </button>
        {savedDraft && <output>{tr("ذخیره شد", "Draft saved")}</output>}
        <button
          onClick={async () => show(await run("review_summary", d, true))}
        >
          {l("preview")}
        </button>
        {preview && (
          <>
            <Summary report={preview} />
            <DecisionSupport r={preview} />
            {preview.unresolved.map((x: Row) => (
              <p key={x.id}>
                {tr("تعهد باز", "Open commitment")} · {x.title} · {x.due_date}
              </p>
            ))}
            {d.next_action && !d.followup_id && (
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
            {d.create_followup && !d.followup_id && (
              <Field
                name="estimated_minutes"
                kind="positive"
                value={d.minutes}
                onChange={(v) => set({ ...d, minutes: v })}
              />
            )}
            {d.followup_id && (
              <p>
                {tr(
                  "کار پیگیری قبلی حفظ می‌شود.",
                  "The existing follow-up is retained.",
                )}{" "}
                {d.followup_id}
              </p>
            )}
            <div className="line">
              <button className="primary" onClick={() => save(false)}>
                {tr("ثبت نسخه", "Save snapshot")}
              </button>
              <button onClick={() => save(true)}>
                {tr("رد کردن", "Skip")}
              </button>
              <button onClick={() => go("goals")}>{l("goals")}</button>
              <button onClick={() => go("today")}>{l("today")}</button>
            </div>
          </>
        )}
      </section>
      {state.review_drafts?.map((r: Row) => {
        const data = JSON.parse(r.data_json);
        return (
          <button key={r.id} onClick={() => resume(data)}>
            {tr("ادامهٔ پیش‌نویس", "Resume draft")} · {l(data.kind)} · {data.to}
          </button>
        );
      })}
      {state.pending_reviews?.map((r: Row) => (
        <section key={r.id}>
          <p>
            {tr("بازبینی برنامه‌ریزی‌شده", "Scheduled review")} · {l(r.kind)} ·{" "}
            {r.next_date} · {r.next_action}
          </p>
          <button
            onClick={() =>
              resume({
                kind: r.kind,
                to: r.next_date,
                from: periodStart(r.next_date, r.kind, state.settings),
              })
            }
          >
            {tr("انجام یا رد بازبینی", "Review or skip")}
          </button>
        </section>
      ))}
      <Records
        t="periodic_reviews"
        custom={(r) => (
          <>
            <h3>
              {l(r.kind)} · {r.range_end} · v{r.version_no || 1} · {l(r.status)}
            </h3>
            <Summary report={JSON.parse(r.snapshot_json)} />
            <DecisionSupport r={JSON.parse(r.snapshot_json)} />
            <button
              onClick={() => {
                const snap = JSON.parse(r.snapshot_json);
                resume({
                  kind: r.kind,
                  from: r.range_start,
                  to: r.range_end,
                  previous_id: r.id,
                  notes: r.notes,
                  obstacles: r.obstacles,
                  decisions: r.decisions,
                  next_date: r.next_date,
                  next_action: r.next_action,
                  followup_id: r.followup_id,
                  ...snap.filters,
                });
              }}
            >
              {tr("اصلاح در نسخهٔ تازه", "Correct in new version")}
            </button>
            {r.status === "confirmed" && <Handoff review={r} />}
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
              onClick={() => download("review.md", reviewMarkdown(r, fa))}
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
  const { state, tr, rows, go, run, edit, l } = useApp();
  const last = state.navigation?.previous;
  const step = state.navigation?.restart_step;
  return (
    <>
      <section>
        <h2>{tr("بازگشت آرام", "Return at your own pace")}</h2>
        <DayLog />
        <button onClick={() => edit("study_sessions")}>
          {tr("ثبت مطالعهٔ گزارش‌نشده", "Log missed study")}
        </button>
        {state.pause ? (
          <div>
            <p>
              {state.pause.reason} · {state.pause.start_date} –{" "}
              {state.pause.end_date ?? "…"}
            </p>
            <button
              onClick={() => run("return_from_pause", { id: state.pause.id })}
            >
              {tr("بازگشت امروز", "Return today")}
            </button>
          </div>
        ) : (
          <div className="line">
            {["illness", "vacation"].map((reason) => (
              <button
                key={reason}
                onClick={() =>
                  edit("interruptions", {
                    status: "pause",
                    start_date: state.today,
                    reason: l(reason),
                    excluded_from_consistency: 1,
                  })
                }
              >
                {l(reason)}
              </button>
            ))}
          </div>
        )}
        {last?.resource_id && !last.resource_missing && (
          <FileLinks owner="resources" id={last.resource_id} />
        )}
        {last?.id && <FileLinks owner="study_sessions" id={last.id} />}
        {!!last?.project_closed && (
          <p>
            {tr(
              "پروژه فعال نیست. ادامه به‌صورت مستقل خواهد بود.",
              "The project is inactive. Continuing starts an independent session.",
            )}
          </p>
        )}
        {!!last?.resource_missing && (
          <p>
            {tr(
              "منبع در زباله‌دان است. برای اتصال دوباره آن را بازگردانید.",
              "Restore the deleted resource to relink it.",
            )}
          </p>
        )}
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
                        checkpoint_id: last.id,
                        resource_id: last.resource_missing
                          ? null
                          : last.resource_id,
                        node_id: last.node_id,
                        language_id: last.language_id,
                        skill_id: last.skill_id,
                        project_id: last.project_closed
                          ? null
                          : last.project_id,
                        task_id: last.can_resume_task ? last.task_id : null,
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
      {!state.pause && <Planner recover />}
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
