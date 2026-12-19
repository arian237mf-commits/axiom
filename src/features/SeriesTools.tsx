import { useState, useEffect } from "react";
import { useApp, type Row } from "../app/context";
export function SeriesTools({ rule }: { rule: Row }) {
  const { state, run, tr, l } = useApp();
  const first = rule.start_date > state.today ? rule.start_date : state.today;
  const [date, setDate] = useState(first),
    [start, setStart] = useState(""),
    [end, setEnd] = useState(rule.end_date || ""),
    [clock, setClock] = useState(rule.end_clock || ""),
    [span, setSpan] = useState(String(rule.span_days ?? "")),
    [keep, setKeep] = useState(false),
    [frequency, setFrequency] = useState(rule.frequency),
    [days, setDays] = useState<string[]>(
      rule.days?.split(",").map((d: string) => d.trim()) || [],
    );
  if (rule.ended)
    return <small>{tr("تکرار پایان یافته است", "Series ended")}</small>;
  if (rule.end_date && rule.end_date < first) return null;
  async function change(action: string) {
    if (
      !date ||
      !(await confirm(
        tr(
          "تغییر این برنامه از تاریخ انتخابی تأیید شود؟",
          "Confirm this change from the selected date?",
        ),
      ))
    )
      return;
    await run("series_change", {
      id: rule.id,
      revision: rule.revision,
      keep_started: keep,
      start_date: start || date,
      end_date: end || null,
      span_days: span === "" ? null : Number(span),
      end_clock: clock || null,
      date,
      action,
      frequency,
      days: frequency === "weekdays" ? days.join(",") : null,
    });
  }
  return (
    <details>
      <summary>{tr("مدیریت تکرار", "Manage recurrence")}</summary>
      <label>
        {l("date")}
        <input
          type="date"
          min={first}
          max={rule.end_date || undefined}
          value={date}
          onChange={(e) => setDate(e.target.value)}
        />
      </label>
      <label>
        <input
          type="checkbox"
          checked={keep}
          onChange={(e) => setKeep(e.target.checked)}
        />
        {tr(
          "کار آغازشده را نگه دار و استثناهای خارج از الگو را غیرفعال کن",
          "Keep started tasks and retain out-of-pattern moves as inactive exceptions",
        )}
      </label>
      <button onClick={() => change(rule.paused ? "resume" : "pause")}>
        {rule.paused ? tr("ادامه", "Resume") : tr("توقف", "Pause")}
      </button>
      {!rule.paused && (
        <>
          <button onClick={() => change("skip")}>
            {tr("رد این رخداد", "Skip this occurrence")}
          </button>
          <label>
            {l("frequency")}
            <select
              value={frequency}
              onChange={(e) => setFrequency(e.target.value)}
            >
              {["daily", "weekly", "monthly", "weekdays"].map((f) => (
                <option key={f} value={f}>
                  {l(f)}
                </option>
              ))}
            </select>
          </label>
          {frequency === "weekdays" && (
            <div className="line">
              {Array.from({ length: 7 }, (_, i) => String(i)).map((d, i) => (
                <label key={d}>
                  <input
                    type="checkbox"
                    checked={days.includes(d)}
                    onChange={() =>
                      setDays(
                        days.includes(d)
                          ? days.filter((v) => v !== d)
                          : [...days, d],
                      )
                    }
                  />
                  {new Date(Date.UTC(2026, 0, 4 + i)).toLocaleDateString(
                    state.settings.locale === "en" ? "en" : "fa",
                    { weekday: "short", timeZone: "UTC" },
                  )}
                </label>
              ))}
            </div>
          )}
          <label>
            {tr("آغاز الگوی جدید", "New pattern starts")}
            <input
              type="date"
              min={date}
              value={start || date}
              onChange={(e) => setStart(e.target.value)}
            />
          </label>
          <label>
            {l("end_date")}
            <input
              type="date"
              min={start || date}
              value={end}
              onChange={(e) => setEnd(e.target.value)}
            />
          </label>
          {rule.event_id && (
            <>
              <label>
                {tr(
                  "تعداد روز تا پایان هر رخداد",
                  "Days from start to each end",
                )}
                <input
                  type="number"
                  min="0"
                  max="366"
                  value={span}
                  onChange={(e) => setSpan(e.target.value)}
                />
              </label>
              <label>
                {tr(
                  "ساعت پایان رخدادهای زمان‌دار",
                  "End clock for timed events",
                )}
                <input
                  type="time"
                  value={clock}
                  onChange={(e) => setClock(e.target.value)}
                />
              </label>
            </>
          )}
          <button
            disabled={
              (frequency === "weekdays" && !days.length) ||
              (start && start < date) ||
              (end && end < (start || date))
                ? true
                : false
            }
            onClick={() => change("future")}
          >
            {tr("این رخداد و آینده", "This and future occurrences")}
          </button>
        </>
      )}
      <button onClick={() => change("cancel")}>
        {tr("پایان همهٔ تکرارها از این تاریخ", "End all segments from date")}
      </button>
    </details>
  );
}
export function HabitDay() {
  const { state, run, tr, l } = useApp();
  const [day, setDay] = useState(state.today),
    [items, set] = useState<Row[]>([]);
  useEffect(() => {
    let live = true;
    if (day)
      void run("habit_day", { date: day }, true).then((r) => {
        if (live) set(r || []);
      });
    return () => {
      live = false;
    };
  }, [day, state.revision]);
  return (
    <section>
      <label>
        {l("date")}
        <input
          type="date"
          max={state.today}
          value={day}
          onChange={(e) => setDay(e.target.value)}
        />
      </label>
      {items.map(({ rule, log, skipped }) => (
        <article key={rule.id}>
          <strong>{rule.habit}</strong> ·{" "}
          {log ? l(log.status) : tr("ثبت نشده", "Unrecorded")} ·{" "}
          {log?.value ?? "—"}
          {!skipped && day <= state.today && (
            <div className="line">
              {["done", "missed", "skipped"].map((status) => (
                <button
                  key={status}
                  onClick={async () => {
                    const raw =
                      status === "done"
                        ? prompt(l("value"), String(log?.value ?? ""))
                        : null;
                    if (status === "done" && raw === null) return;
                    const value =
                      status === "missed"
                        ? 0
                        : raw?.trim()
                          ? Number(raw)
                          : null;
                    if (
                      value !== null &&
                      (!Number.isFinite(value) || value < 0)
                    )
                      return;
                    await run("save", {
                      table: "habit_logs",
                      id: log?.id,
                      data: {
                        habit_id: rule.habit_id,
                        local_date: day,
                        status,
                        value,
                      },
                    });
                  }}
                >
                  {l(status)}
                </button>
              ))}
            </div>
          )}
        </article>
      ))}
    </section>
  );
}
