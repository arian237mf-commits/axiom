import { useState } from "react";
import { useApp, Field, type Row } from "../app/context";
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
  const { prefs, tr, run } = useApp();
  const defaults: Row = {
    locale: "fa",
    timezone: Intl.DateTimeFormat().resolvedOptions().timeZone,
    theme: "light",
    calendar: "persian",
    week_start: 6,
    weights: [0.3, 0.25, 0.2, 0.15, 0.1],
    font_size: 15,
    auto_backup: 1,
    journal_mood: 1,
    journal_energy: 1,
    keep_days: 7,
    keep_weeks: 4,
    keep_months: 3,
    quick_key: "Ctrl+Alt+A",
    focus_key: "Ctrl+Alt+F",
    notifications: 1,
    morning: "09:00",
    quiet_start: "22:00",
    quiet_end: "08:00",
    confirmed_courses: "",
    exam_days: 21,
    review_limit: 20,
    fresh_days: 90,
    review_days: "1,3,7,14,30,60,90,180",
    window_days: 7,
    daily_limit: 5,
    delay_hours: 72,
    project_cap: 1,
    idea_days: 7,
    sample_minutes: 120,
    sample_days: 3,
    drift_info: 15,
    drift_review: 25,
    recovery_days: 3,
    reserve_bp: 1500,
    pomodoro: 25,
    break_minutes: 5,
  };
  const [d, set] = useState<Row>({ ...defaults, ...prefs });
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
