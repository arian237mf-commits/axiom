import { useState } from "react";
import { useApp, Field, type Row } from "../app/context";
import { api } from "../contracts/api";
import defaults from "../contracts/preferences.json";
import { NativeSettings } from "../app/native";
import { Data } from "./Data";
import { Records } from "../components/Records";
const fields: Record<string, string> = {
  locale: "fa|en",
  timezone: "text",
  display_name: "text",
  calendar: "persian|gregory",
  theme: "light|dark",
  week_start: "int",
  font_size: "int",
  reduced_motion: "bool",
  hide_priorities: "bool",
  hide_events: "bool",
  hide_areas: "bool",
  hide_week: "bool",
  reverse_widgets: "bool",
  journal_search: "bool",
  journal_mood: "bool",
  journal_energy: "bool",
  daily_capacity: "int",
  weekly_capacity: "int",
  delay_hours: "int",
  project_cap: "positive",
  idea_days: "int",
  sample_minutes: "int",
  sample_days: "int",
  drift_info: "positive",
  drift_review: "positive",
  confirmed_courses: "text",
  exam_days: "positive",
  review_limit: "positive",
  fresh_days: "positive",
  review_days: "text",
  window_days: "positive",
  recovery_days: "int",
  reserve_bp: "bp",
  pomodoro: "positive",
  break_minutes: "positive",
  tray: "bool",
  widget: "bool",
  on_top: "bool",
  hotkeys: "bool",
  quick_key: "text",
  focus_key: "text",
  notifications: "bool",
  morning: "time",
  quiet_start: "time",
  quiet_end: "time",
  daily_limit: "int",
  disabled: "text",
  auto_backup: "bool",
  keep_days: "positive",
  keep_weeks: "positive",
  keep_months: "positive",
};
export function Settings() {
  const { prefs, tr, run, l, go, state } = useApp();
  const [d, set] = useState<Row>({ ...prefs });
  const [choice, choose] = useState("pomodoro"),
    [typed, write] = useState("");
  async function reset(all: boolean) {
    if (
      await run(
        "reset_settings",
        all ? { all, confirm: typed } : { keys: [choice] },
      )
    ) {
      const result = await api("state", { route: "settings" });
      set(result.settings);
      write("");
    }
  }
  return (
    <>
      <section>
        <h2>{tr("ترجیحات", "Preferences")}</h2>
        <button
          onClick={() =>
            set({ ...defaults, timezone: d.timezone, locale: d.locale })
          }
        >
          {tr(
            "پیش‌نمایش پیش‌فرض‌ها؛ برای اعمال ذخیره کنید",
            "Preview defaults · save to apply",
          )}
        </button>
        <details>
          <summary>{tr("بازنشانی ترجیحات", "Reset preferences")}</summary>
          <p>
            {tr(
              "رکوردها و برنامهٔ سالانه حفظ می‌شوند. تغییرات ذخیره‌نشده کنار گذاشته می‌شوند.",
              "Records and the annual plan are preserved. Unsaved edits will be discarded.",
            )}
          </p>
          <label htmlFor="reset-key">{tr("گزینه", "Preference")}</label>
          <select
            id="reset-key"
            value={choice}
            onChange={(e) => choose(e.target.value)}
          >
            {Object.keys(defaults).map((k) => (
              <option key={k} value={k}>
                {l(k)}
              </option>
            ))}
          </select>
          <button onClick={() => reset(false)}>
            {tr("بازنشانی گزینه", "Reset selected preference")}
          </button>
          <label>
            {tr("برای بازنشانی همه بنویسید", "To reset all preferences type")}{" "}
            DEFAULTS
            <input value={typed} onChange={(e) => write(e.target.value)} />
          </label>
          <button disabled={typed !== "DEFAULTS"} onClick={() => reset(true)}>
            {tr("بازنشانی همهٔ ترجیحات", "Reset all preferences")}
          </button>
        </details>
        <details>
          <summary>
            {tr("ظرفیت و سهم حوزه‌ها", "Capacity and allocation")}
          </summary>
          <p>
            {tr(
              "سقف روز و هفته بر حسب دقیقه است. مقدار خالی سقف اضافی ایجاد نمی‌کند. برای تغییر سهم مصوب درخواست تغییر لازم است.",
              "Daily and weekly limits use minutes. Leave blank for no extra cap. Published allocations require an approved change.",
            )}
          </p>
          {state.shares?.map((a: Row) => (
            <p key={a.title}>
              {a.title} · {a.target_bp / 100}%
            </p>
          ))}
          <button onClick={() => go("goals")}>
            {state.strategy_locked
              ? tr("درخواست تغییر", "Request change")
              : l("goals")}
          </button>
        </details>
        <form
          className="form"
          onSubmit={(e) => {
            e.preventDefault();
            void run("settings", d);
          }}
        >
          {Object.entries(fields).map(([k, kind]) => (
            <Field
              key={k}
              name={k}
              kind={kind}
              value={d[k]}
              required={["locale", "timezone"].includes(k)}
              onChange={(x) => set({ ...d, [k]: x })}
            />
          ))}
          <fieldset className="full">
            <legend>
              {tr(
                "وزن پیشنهادها · جمع برابر یک",
                "Planner weights · sum to one",
              )}
            </legend>
            <div className="form">
              {(d.weights as number[]).map((v, i) => (
                <Field
                  key={i}
                  kind="number"
                  name={
                    ["priority", "urgency", "gap", "readiness", "continuity"][i]
                  }
                  value={v}
                  onChange={(x) => {
                    const weights = [...d.weights];
                    weights[i] = x;
                    set({ ...d, weights });
                  }}
                />
              ))}
            </div>
          </fieldset>
          <footer>
            <button className="primary">{tr("ذخیره", "Save")}</button>
          </footer>
        </form>
      </section>
      <Records t="life_areas" />
      <NativeSettings />
      <Data />
    </>
  );
}
