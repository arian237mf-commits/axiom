import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { type Row, useApp } from "./context";
import { api } from "../contracts/api";
export const desktop = !!(window as any).__TAURI_INTERNALS__?.metadata
  ?.currentWindow;
export const isWidget = desktop && getCurrentWindow().label === "widget";
export function useNative(update: () => void, notify: (v: string) => void) {
  useEffect(() => {
    if (!desktop) return;
    const un = [
      listen("dirty", update),
      listen<string>("fault", (e) => notify(e.payload)),
      listen<string>("navigate", async (e) => {
        const r = e.payload;
        if (r === "capture") {
          window.dispatchEvent(new Event("quick"));
          return;
        }
        if (r === "start") {
          try {
            const s = await api("state");
            if (!s.focus || s.focus.state === "paused")
              await api(
                s.focus ? "resume" : "start",
                s.focus ? { id: s.focus.id } : { mode: "quick" },
                s.revision,
              );
            update();
          } catch {
            notify("FOCUS");
          }
        }
        if (["start", "focus", "dashboard"].includes(r))
          location.hash = "/" + (r === "start" ? "focus" : r);
      }),
    ];
    const onVisible = () => {
      if (!document.hidden) update();
    };
    document.addEventListener("visibilitychange", onVisible);
    return () => {
      un.forEach((p) => p.then((f) => f()));
      document.removeEventListener("visibilitychange", onVisible);
    };
  }, []);
}
export function Widget() {
  const [state, set] = useState<Row>({}),
    [delta, draw] = useState(0);
  const send = (action: string) => invoke<Row>("companion", { action });
  useEffect(() => {
    const load = () =>
      send("state").then((x) => {
        set(x);
        draw(0);
      });
    void load();
    const stop = listen("dirty", load);
    return () => {
      void stop.then((f) => f());
    };
  }, []);
  useEffect(() => {
    if (!state.running) return;
    const h = setInterval(() => draw((x) => x + 1), 1000);
    return () => clearInterval(h);
  }, [state.running]);
  const fa = state.locale !== "en",
    sec = (state.seconds || 0) + delta;
  return (
    <section dir={fa ? "rtl" : "ltr"}>
      <h2>{state.mission || "AXIOM"}</h2>
      <p>{state.action}</p>
      <h1 dir="ltr">
        {Math.floor(sec / 60)}:{String(sec % 60).padStart(2, "0")}
      </h1>
      <div className="line">
        <button className="primary" onClick={() => send("focus")}>
          {fa ? "تمرکز" : "Focus"}
        </button>
        <button onClick={() => send("capture")}>
          + {fa ? "ثبت سریع" : "Capture"}
        </button>
        <button onClick={() => send("dashboard")}>AXIOM</button>
      </div>
    </section>
  );
}
export function NativeSettings() {
  const { state, tr, notify, run, rows, l } = useApp(),
    [status, set] = useState<Row>();
  const act = (action: string) =>
    invoke<Row>("native", { action })
      .then(set)
      .catch(() => notify("NATIVE"));
  useEffect(() => {
    if (desktop) void act("status");
  }, [state.revision]);
  return (
    <section>
      <h2>{tr("اعلان‌ها و ویندوز", "Notifications & Windows")}</h2>
      <p>
        {tr(
          "پس از خروج یا در خواب سیستم، اعلان‌ها اجرا نمی‌شوند. محتوای خصوصی در اعلان نمایش داده نمی‌شود.",
          "Reminders pause during sleep or after Quit. Notifications hide private content.",
        )}
      </p>
      {status && (
        <div className="line">
          <button onClick={() => act(status.autostart ? "disable" : "enable")}>
            {tr("شروع همراه ویندوز", "Autostart")} ·{" "}
            {status.autostart ? "✓" : "—"}
          </button>
          <button onClick={() => act("quit")}>{tr("خروج", "Quit")}</button>
          {status.conflict && (
            <b role="alert">
              {tr(
                "میان‌بر در دسترس نیست، ترکیب را تغییر دهید.",
                "Shortcut unavailable. Choose another combination.",
              )}
            </b>
          )}
        </div>
      )}
      {rows("reminders")
        .filter((r) => r.status === "attempted")
        .map((r) => (
          <article className="line" key={r.id}>
            <b>{l(r.kind)}</b>
            <button
              onClick={() =>
                (location.hash =
                  "/" +
                  ((
                    {
                      review: "study",
                      task: "today",
                      calendar: "calendar",
                      timer: "focus",
                      checkin: "reviews",
                    } as Row
                  )[r.kind] || "dashboard"))
              }
            >
              {tr("باز کردن", "Open")}
            </button>
            {[10, 30, 60, 0].map((minutes) => (
              <button
                key={minutes}
                onClick={() => run("snooze", { minutes, id: r.id })}
              >
                {minutes ? "+" + minutes + " min" : "×"}
              </button>
            ))}
          </article>
        ))}
    </section>
  );
}
