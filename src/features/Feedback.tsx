import { useMemo, useState } from "react";
import { Field, useApp, type Row } from "../app/context";
import { download } from "../components/Files";
import { csv } from "../components/Tools";
import { reportRows } from "../contracts/analytics";

function Grid({
  label,
  items,
  columns,
}: {
  label: string;
  items: Row[];
  columns: string[];
}) {
  const { l, tr } = useApp();
  const [page, move] = useState(0);
  const start =
    Math.min(page, Math.max(0, Math.ceil(items.length / 50) - 1)) * 50;
  if (!items.length)
    return (
      <p>
        {label} · {tr("بدون داده", "No records")}
      </p>
    );
  return (
    <div style={{ overflowX: "auto" }}>
      <table>
        <caption>
          {label} · {items.length}
        </caption>
        <thead>
          <tr>
            {columns.map((k) => (
              <th scope="col" key={k}>
                {l(k)}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {items.slice(start, start + 50).map((row, i) => (
            <tr key={i}>
              {columns.map((k) => (
                <td key={k}>
                  <bdi>{row[k] == null ? "—" : String(row[k])}</bdi>
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
      {items.length > 50 && (
        <div className="line">
          <button disabled={!start} onClick={() => move(start / 50 - 1)}>
            {tr("قبلی", "Previous")}
          </button>
          {start + 1}–{Math.min(start + 50, items.length)}
          <button
            disabled={start + 50 >= items.length}
            onClick={() => move(start / 50 + 1)}
          >
            {tr("بعدی", "Next")}
          </button>
        </div>
      )}
    </div>
  );
}
export function ReportTables({ r }: { r: Row }) {
  const { tr, l } = useApp();
  const [open, toggle] = useState(false);
  const rows = useMemo(() => (open ? reportRows(r) : []), [r, open]);
  const totals = r.totals ?? {},
    c = r.curriculum ?? {};
  const pct = (n: number | null) =>
    n == null ? "—" : (100 * n).toFixed(2) + "%";
  return (
    <section>
      <h2>{tr("زمان، خروجی و شواهد", "Time, output and evidence")}</h2>
      <p>
        {tr("دقیقهٔ پذیرفته‌شده / اصلاح‌شده", "Accepted / adjusted minutes")} ·{" "}
        {totals.baseline_minutes} / {totals.adjusted_minutes} ·{" "}
        {tr("نسبت مدت واقعی به اصلاح‌شده", "Actual / adjusted duration")}{" "}
        {pct(totals.ratio)}
      </p>
      <p>
        {tr("زمان برآوردی باقی‌مانده", "Estimated minutes remaining")} ·{" "}
        {r.completion.remaining_minutes}′ ·{" "}
        {tr("بدون برآورد", "Without estimate")} {r.completion.unknown_estimates}
      </p>
      <p>
        {tr("پوشش تا پایان بازه", "Coverage at period end")} · {c.covered} /{" "}
        {c.topics} · {pct(c.ratio)} · {tr("دارای شاهد تسلط", "Assessed topics")}{" "}
        {c.assessed}
      </p>
      <p>
        {tr(
          "فعالیت در روزهای برنامه‌دارِ معلوم",
          "Active share of known planned days",
        )}{" "}
        · {pct(r.consistency.ratio)} ·{" "}
        {tr("روزهای با صفر ثبت‌شده", "Confirmed zero days")}{" "}
        {r.consistency.zero}
      </p>
      <details>
        <summary>{tr("تعریف شاخص‌ها", "Metric definitions")}</summary>
        <p>
          {tr(
            "زمان از جلسات ثبت‌شده است. سهم فعالیت روزها فقط روزهای دارای گزارش یا صفر صریح را در نظر می‌گیرد. روز استراحت و توقف کنار گذاشته می‌شود. خروجی هر جلسه یک نتیجهٔ نوشته‌شده است. بخش پوشش، مبحث‌های دارای نتیجه یا ارزیابی معتبر را می‌شمارد. سطح نامعلوم خالی است.",
            "Time sums study seconds once. Consistency divides logged planned days by logged plus explicitly zero planned days, excluding rest and pauses. Each written outcome counts once per session. Coverage counts topics with output or verified evidence. A dash indicates missing data.",
          )}
        </p>
        <p>
          {tr(
            "مخرج تکمیل، کارهای متمایز متعهدشده با موعد تا پایان بازه است. بازهٔ موقت سهم‌ها را عوض می‌کند، ولی تعهدهای راهبردی ثابت می‌مانند.",
            "Completion counts distinct committed tasks due by the cutoff. Remaining work uses current estimates for commitments or deadlines in the range. Temporary shares leave published history intact.",
          )}
        </p>
      </details>
      <Grid
        label={tr("نسبت مدت در هر حوزه", "Duration by area")}
        items={(r.allocation ?? []).map((x: Row) => ({
          ...x,
          percent: pct(x.ratio),
        }))}
        columns={[
          "title",
          "base_minutes",
          "adjusted_minutes",
          "actual_seconds",
          "percent",
        ]}
      />
      <Grid
        label={tr("روزها و نسخه‌ها", "Days and versions")}
        items={r.series.map((d: Row) => ({
          ...d,
          ...d.strategy,
          state: l(d.state),
          accepted_total: d.cumulative[0],
          adjusted_total: d.cumulative[1],
          actual_total: d.cumulative[2],
        }))}
        columns={[
          "day",
          "state",
          "accepted_total",
          "adjusted_total",
          "actual_total",
          "season",
          "weekly_minutes",
          "approved",
          "anchor",
        ]}
      />
      {r.milestones?.length > 0 && (
        <ol>
          {r.milestones.map((m: Row) => (
            <li key={m.id}>
              <time>{m.due_date ?? "—"}</time> · {m.title}{" "}
              {m.value != null && (
                <progress value={m.value} max={1} aria-label={m.title} />
              )}
            </li>
          ))}
        </ol>
      )}
      {c.topics > 0 && (
        <progress
          value={c.covered}
          max={c.topics}
          aria-label={tr("پوشش مباحث", "Topic coverage")}
        />
      )}
      <Grid
        label={l("milestones")}
        items={r.milestones ?? []}
        columns={["due_date", "goal", "title", "coverage", "value"]}
      />
      <Grid
        label={tr("پوشش فصل‌ها و مباحث", "Chapters and topics")}
        items={r.chapters ?? []}
        columns={[
          "course",
          "chapter",
          "title",
          "first_study",
          "last_study",
          "period_sessions",
          "covered",
          "level",
          "effective_date",
        ]}
      />
      <Grid
        label={tr("ارزیابی‌های هم‌شرط", "Comparable scores")}
        items={r.trends ?? []}
        columns={[
          "scope",
          "assessed_date",
          "type",
          "rubric",
          "conditions",
          "difficulty",
          "scoring_system",
          "raw_score",
          "max_score",
          "fraction",
          "previous",
          "previous_id",
        ]}
      />
      <Grid
        label={l("interruptions")}
        items={r.exceptions}
        columns={[
          "start_date",
          "end_date",
          "status",
          "capacity_override",
          "returned_on",
        ]}
      />
      <Grid
        label={tr("روند خروجی یادگیری", "Learning outputs")}
        items={r.learning_outputs ?? []}
        columns={["day", "kind", "node_id", "id"]}
      />
      <Grid
        label={tr("سابقهٔ مرور", "Review activity")}
        items={r.review_activity ?? []}
        columns={[
          "local_date",
          "outcome",
          "stage_before",
          "stage_after",
          "due_before",
          "due_after",
        ]}
      />
      <div className="line">
        <button
          onClick={() =>
            download("analytics.csv", csv(rows.length ? rows : reportRows(r)))
          }
        >
          {tr("همهٔ داده‌های گزارش", "All report fields")} · CSV
        </button>
        <button onClick={() => download("analytics.json", r)}>JSON ↓</button>
      </div>
      <details onToggle={(e) => toggle(e.currentTarget.open)}>
        <summary>{tr("منابع و محاسبات", "Sources and calculations")}</summary>
        {open && (
          <Grid
            label={tr("جزئیات گزارش", "Report detail")}
            items={rows}
            columns={["day", "source_id", "path", "unit", "known", "value"]}
          />
        )}
      </details>
    </section>
  );
}
export function DecisionSupport({ r }: { r: Row }) {
  const { tr, l } = useApp();
  return (
    <>
      {r.totals && (
        <p>
          {tr("پذیرفته‌شده / اصلاح‌شده (دقیقه)", "Accepted / adjusted minutes")}{" "}
          · {r.totals.baseline_minutes} / {r.totals.adjusted_minutes} ·{" "}
          {r.timezone}
        </p>
      )}
      {r.prior && (
        <p>
          {tr("بازهٔ قبل", "Prior period")} · {r.prior.from} – {r.prior.to} ·{" "}
          {r.prior.totals.actual_seconds ?? "—"} s · {l("outputs")}{" "}
          {r.prior.outputs}
        </p>
      )}
      {r.missing?.length > 0 && (
        <p>
          {tr("اطلاعات ناکافی", "Missing information")} ·{" "}
          {r.missing.map(l).join(" · ")}
        </p>
      )}
      <Grid
        label={tr("موعدهای هفت روز آینده", "Deadlines in the next seven days")}
        items={r.upcoming ?? []}
        columns={["title", "due_date", "due_time"]}
      />
      <Grid
        label={tr("مرورهای باز", "Outstanding reviews")}
        items={r.outstanding ?? []}
        columns={["title", "due_date"]}
      />
      {r.risks?.map((x: Row) => (
        <p key={x.id}>
          {x.title} · {x.reasons?.map(l).join(" · ")} · {x.due_date}
        </p>
      ))}
    </>
  );
}
export function DayLog() {
  const { state, run, tr, l } = useApp();
  const [date, set] = useState(state.today),
    [choice, select] = useState("unknown"),
    [saved, done] = useState("");
  return (
    <details>
      <summary>{tr("تعیین وضعیت روز", "Clarify a day")}</summary>
      <Field name="date" kind="date" value={date} onChange={set} />
      <Field
        name="state"
        kind="unknown|unlogged|zero|holiday"
        value={choice}
        onChange={select}
      />
      <button
        disabled={!date || !choice || date > state.today}
        onClick={async () => {
          if (await run("day_observation", { date, state: choice }))
            done(date + " · " + l(choice));
        }}
      >
        {l("save")}
      </button>{" "}
      <output>{saved}</output>
    </details>
  );
}

export function Handoff({ review }: { review: Row }) {
  const { tr, l, run, state, go } = useApp();
  const start = shift(
    periodStart(
      review.range_end > state.today ? review.range_end : state.today,
      "weekly",
      state.settings,
    ),
    7,
  );
  const report = JSON.parse(review.snapshot_json);
  const reduce =
    report.consistency?.unknown > 0 || report.consistency?.zero > 0;
  const [action, select] = useState("week"),
    [input, set] = useState<Row>({
      date: start,
      mode: reduce ? "minimum" : "standard",
    }),
    [preview, show] = useState<Row>();
  return (
    <details>
      <summary>{tr("تصمیم و برنامهٔ بعدی", "Next-period handoff")}</summary>
      <div className="line">
        <button
          onClick={() => {
            select("week");
            show(undefined);
          }}
        >
          {tr("هفتهٔ بعد", "Next week")}
        </button>
        {state.can_propose && (
          <button
            onClick={() => {
              select("change");
              show(undefined);
            }}
          >
            {tr("درخواست تغییر ظرفیت", "Propose strategic capacity change")}
          </button>
        )}
      </div>
      <p>
        {action === "change"
          ? tr(
              "این پیشنهاد برای بررسی و تصویب به برنامهٔ راهبردی می‌رود.",
              "Submit a pending change for separate strategic approval.",
            )
          : reduce
            ? tr(
                "به دلیل روزهای فاقد فعالیت ثبت‌شده، حالت حداقل پیشنهاد شده است. روزهای پذیرفته‌شده حفظ می‌شوند.",
                "Minimum mode is suggested because some planned days lack activity. Accepted schedules are retained.",
              )
            : tr(
                "روزهای پذیرفته‌شده حفظ می‌شوند.",
                "Accepted schedules are retained.",
              )}
      </p>
      <div className="form">
        {Object.entries(
          action === "week"
            ? {
                date: "date",
                mode: "minimum|standard|deep",
                start: "time",
                end: "time",
                cap: "positive",
                weekly_cap: "positive",
              }
            : { weekly_minutes: "positive", reason: "long" },
        ).map(([k, kind]) => (
          <Field
            key={k}
            kind={kind}
            name={k}
            value={input[k]}
            onChange={(v) => {
              set({ ...input, [k]: v });
              show(undefined);
            }}
          />
        ))}
      </div>
      <button
        onClick={async () =>
          show(
            await run(
              "preview_handoff",
              { review_id: review.id, action, input },
              true,
            ),
          )
        }
      >
        {tr("بررسی پیشنهاد", "Preview decision")}
      </button>
      {preview?.applied ? (
        <p role="status">
          {tr("ثبت شد", "Applied")} · {preview.target}{" "}
          <button onClick={() => go(action === "week" ? "today" : "goals")}>
            {l(action === "week" ? "today" : "goals")}
          </button>
        </p>
      ) : (
        preview && (
          <>
            {action === "week" ? (
              preview.days.map((day: Row) => (
                <details key={day.date}>
                  <summary>
                    {day.date} · {l(day.status)} · {day.plan?.total ?? "—"}′
                  </summary>
                  {day.plan && <Blocks p={day.plan} />}{" "}
                  {day.conflicts?.map((v: Row) => (
                    <p key={v.id}>
                      {v.title} · {l(v.reason)}
                    </p>
                  ))}
                </details>
              ))
            ) : (
              <>
                <p>
                  {preview.old ?? "—"} → {preview.minutes}′ · {preview.reason}
                </p>
                <pre dir="ltr">{JSON.stringify(preview.impact, null, 2)}</pre>
              </>
            )}
            <button
              onClick={async () =>
                show(
                  await run("apply_handoff", {
                    review_id: review.id,
                    action,
                    input,
                    proposal: { fingerprint: preview.fingerprint },
                    confirm: true,
                  }),
                )
              }
            >
              {action === "week"
                ? tr("پذیرش روزهای جدید", "Accept new days")
                : tr("ارسال درخواست تغییر", "Submit change request")}
            </button>
            <button onClick={() => show(undefined)}>
              {tr("لغو", "Cancel")}
            </button>
          </>
        )
      )}
    </details>
  );
}
import { Blocks, shift } from "./Execution";
import { periodStart } from "../contracts/period";
