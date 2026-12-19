import { useState, useEffect, useRef, lazy, Suspense } from "react";
import { invoke } from "@tauri-apps/api/core";
import { desktop, isWidget, Widget, useNative } from "./native";
import { createPortal } from "react-dom";
import { message } from "../locales/errors";
import { createRoot } from "react-dom/client";
import "@fontsource-variable/vazirmatn";
import "../styles/main.css";
import { Menu, Settings2, CheckCheck } from "lucide-react";
import { api, stateSchema, type State } from "../contracts/api";
import { Context, label, optionsFor, type Row } from "./context";
const Settings = lazy(() =>
  import("../features/Settings").then((m) => ({ default: m.Settings })),
);
import { Editor } from "../components/Records";
import mark from "../assets/mark.svg";
import { Target } from "lucide-react";
const Goals = lazy(() =>
  import("../features/Plans").then((m) => ({ default: m.Goals })),
);
import { Route } from "lucide-react";
const Roadmap = lazy(() =>
  import("../features/Plans").then((m) => ({ default: m.Roadmap })),
);
import { CalendarCheck } from "lucide-react";
import { Today } from "../features/Execution";
import { CalendarDays } from "lucide-react";
import { Calendar } from "../features/Execution";
import { Network } from "lucide-react";
const Knowledge = lazy(() =>
  import("../features/Learning").then((m) => ({ default: m.Knowledge })),
);
import { BookOpen } from "lucide-react";
const Study = lazy(() =>
  import("../features/Learning").then((m) => ({ default: m.Study })),
);
import { LanguagesIcon } from "lucide-react";
const Languages = lazy(() =>
  import("../features/Learning").then((m) => ({ default: m.Languages })),
);
import { Library } from "lucide-react";
const Resources = lazy(() =>
  import("../features/Learning").then((m) => ({ default: m.Resources })),
);
import { Lightbulb } from "lucide-react";
const Ideas = lazy(() =>
  import("../features/Research").then((m) => ({ default: m.Ideas })),
);
import { FlaskConical } from "lucide-react";
const Projects = lazy(() =>
  import("../features/Research").then((m) => ({ default: m.Projects })),
);
import { NotebookPen } from "lucide-react";
const Journal = lazy(() =>
  import("../features/Research").then((m) => ({ default: m.Journal })),
);
import { TimerIcon } from "lucide-react";
import { Focus } from "../features/Behavior";
import { ClipboardCheck } from "lucide-react";
import { Reviews } from "../features/Behavior";
import { Sprout } from "lucide-react";
import { Recovery } from "../features/Behavior";
import { LayoutDashboard } from "lucide-react";
import { Dashboard, Bar, groups } from "../features/Home";
import { ChartNoAxesCombined } from "lucide-react";
import { Analytics } from "../features/Home";
const routes: Record<
  string,
  { icon: typeof Menu; tables: string[]; page: React.ComponentType }
> = {
  goals: {
    icon: Target,
    page: Goals,
    tables: ["metric_observations", "goal_knowledge_links"],
  },
  roadmap: { icon: Route, page: Roadmap, tables: ["visions"] },
  today: {
    icon: CalendarCheck,
    page: Today,
    tables: [
      "tasks",
      "task_dependencies",
      "task_knowledge_links",
      "capacity_profiles",
      "habits",
      "habit_logs",
      "recurrence_rules",
      "recurrence_exceptions",
    ],
  },
  calendar: {
    icon: CalendarDays,
    page: Calendar,
    tables: ["calendar_events", "recurrence_rules", "recurrence_exceptions"],
  },
  knowledge: {
    icon: Network,
    page: Knowledge,
    tables: [
      "knowledge_nodes",
      "knowledge_edges",
      "assessments",
      "mastery_evidence",
    ],
  },
  study: {
    icon: BookOpen,
    page: Study,
    tables: [
      "study_sessions",
      "notes",
      "problem_records",
      "assessments",
      "mastery_evidence",
      "review_items",
    ],
  },
  languages: {
    icon: LanguagesIcon,
    page: Languages,
    tables: [
      "languages",
      "language_skills",
      "language_records",
      "flashcards",
      "assessments",
      "review_items",
    ],
  },
  resources: {
    icon: Library,
    page: Resources,
    tables: ["resources", "resource_links"],
  },
  ideas: {
    icon: Lightbulb,
    page: Ideas,
    tables: ["ideas", "idea_links", "idea_goals"],
  },
  projects: {
    icon: FlaskConical,
    page: Projects,
    tables: [
      "projects",
      "project_dependencies",
      "experiments",
      "experiment_results",
    ],
  },
  journal: { icon: NotebookPen, page: Journal, tables: ["journal_entries"] },
  focus: {
    icon: TimerIcon,
    page: Focus,
    tables: ["study_sessions", "tasks", "ideas", "resources"],
  },
  reviews: {
    icon: ClipboardCheck,
    page: Reviews,
    tables: ["periodic_reviews"],
  },
  recovery: {
    icon: Sprout,
    page: Recovery,
    tables: ["interruptions", "tasks", "recovery_runs", "study_sessions"],
  },
  dashboard: { icon: LayoutDashboard, page: Dashboard, tables: [] },
  analytics: {
    icon: ChartNoAxesCombined,
    page: Analytics,
    tables: ["study_sessions", "allocation_exceptions"],
  },
  settings: {
    icon: Settings2,
    tables: ["life_areas", "reminders"],
    page: Settings,
  },
};
const current = () => {
  const route = location.hash.slice(2).split("?")[0];
  return Object.hasOwn(routes, route) ? route : "dashboard";
};
function Ready({ route, fail }: { route: string; fail: (v: string) => void }) {
  useEffect(() => {
    if (!desktop) return;
    let second = 0;
    const first = requestAnimationFrame(() => {
      second = requestAnimationFrame(() => {
        invoke("native", {
          action: ["dashboard", "knowledge", "analytics"].includes(route)
            ? "ready_" + route
            : "ready",
        }).catch(() => fail("WINDOW"));
      });
    });
    return () => {
      cancelAnimationFrame(first);
      cancelAnimationFrame(second);
    };
  }, [route, fail]);
  return null;
}
function Shell() {
  const [route, setRoute] = useState(current),
    [state, set] = useState<State>(),
    [error, fail] = useState(""),
    [busy, setBusy] = useState(false),
    [compact, toggle] = useState(false),
    [tick, refresh] = useState(0),
    [editor, show] = useState<{ t: string; r: Row }>();
  const go = (r: string) => (location.hash = "/" + r);
  const update = () => refresh((t) => t + 1);
  useNative(update, fail);
  useEffect(() => {
    const key = (event: KeyboardEvent) => {
      if (
        !event.ctrlKey ||
        !event.shiftKey ||
        document.querySelector("dialog[open]") ||
        event.altKey
      )
        return;
      const next = (
        {
          Digit1: "dashboard",
          Digit2: "knowledge",
          Digit3: "analytics",
        } as Record<string, string>
      )[event.code];
      if (next) {
        event.preventDefault();
        go(next);
      }
    };
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  }, []);
  const fa = state?.settings.locale !== "en";
  function report(e: any) {
    fail(message(e?.code || "IPC", fa) + " " + (e?.details || ""));
  }
  const locked = useRef(false);
  async function run(op: string, p: Row = {}, read = false) {
    if (locked.current) return;
    locked.current = true;
    setBusy(true);
    fail("");
    try {
      const v = await api(op, p, read ? undefined : state?.revision);
      if (!read) update();
      return v;
    } catch (e: any) {
      if (
        (e?.code === "CONFLICT" || e?.code === "PROJECT_CAP") &&
        (await confirm(
          e.code === "PROJECT_CAP"
            ? fa
              ? "سقف پروژه پژوهشی رد شود؟"
              : "Override research project cap?"
            : fa
              ? "تداخل زمانی وجود دارد. ذخیره شود؟"
              : "Scheduling conflict. Save anyway?",
        ))
      ) {
        try {
          const v = await api(op, { ...p, override: true }, state?.revision);
          update();
          return v;
        } catch (err) {
          report(err);
        }
      } else report(e);
    } finally {
      locked.current = false;
      setBusy(false);
    }
  }
  useEffect(() => {
    function nav() {
      setRoute(current());
      show(undefined);
      window.scrollTo(0, 0);
    }
    window.addEventListener("hashchange", nav);
    return () => window.removeEventListener("hashchange", nav);
  }, []);
  useEffect(() => {
    let active = true;
    const tables = routes[route].tables;
    api("state", {
      route,
      tables,
      options: [
        ...new Set([
          "life_areas",
          ...(route === "reviews" ? ["goals"] : []),
          ...(route === "focus" ? ["projects", "languages"] : []),
          ...optionsFor(tables),
        ]),
      ],
    })
      .then((v) => {
        if (active) set(stateSchema.parse(v));
      })
      .catch(report);
    return () => {
      active = false;
    };
  }, [route, tick]);
  useEffect(() => {
    document.documentElement.dir = fa ? "rtl" : "ltr";
    document.documentElement.lang = fa ? "fa" : "en";
    document.documentElement.dataset.theme = state?.settings.theme || "light";
    document.documentElement.style.fontSize =
      Math.max(13, Math.min(24, state?.settings.font_size || 15)) + "px";
  }, [fa, state]);
  const alert = error && (
    <div role="alert" className="error">
      {error}
      <button
        onClick={() => {
          fail("");
          update();
        }}
      >
        ↻
      </button>
    </div>
  );
  if (!state) return alert || <p role="status">در حال خواندن اطلاعات…</p>;
  const Page = routes[route].page;
  return (
    <Context.Provider
      value={{
        busy,
        state,
        fa,
        route,
        go,
        update,
        run,
        edit: (t, r = {}) => show({ t, r }),
        notify: fail,
      }}
    >
      <div className={compact ? "layout compact" : "layout"}>
        <aside>
          <div className="brand">
            <img src={mark} width="38" />
            <b>AXIOM</b>
          </div>
          <nav>
            {groups.map((group, i) => (
              <div className="navgroup" key={i}>
                <small>
                  {
                    (fa
                      ? ["اجرا", "برنامه‌ریزی", "بازبینی", "سیستم"]
                      : ["EXECUTE", "PLAN", "REVIEW", "SYSTEM"])[i]
                  }
                </small>
                {group.map((key) => {
                  const Icon = routes[key].icon;
                  return (
                    <a
                      key={key}
                      href={"#/" + key}
                      title={label(key, fa)}
                      aria-current={key === route ? "page" : undefined}
                    >
                      <Icon />
                      <span>{label(key, fa)}</span>
                    </a>
                  );
                })}
              </div>
            ))}
          </nav>
        </aside>
        <div className="content">
          <header>
            <button aria-label="Menu" onClick={() => toggle(!compact)}>
              <Menu />
            </button>
            <Bar busy={busy} routes={Object.keys(routes)} />
          </header>
          <main aria-busy={busy}>
            {state.demo && <p className="danger">DEMO · محیط نمونه</p>}
            <h1>{label(route, fa)}</h1>
            {state.route === route ? (
              <Suspense fallback={<p role="status">…</p>}>
                <Page key={route} />
                <Ready route={route} fail={fail} />
              </Suspense>
            ) : (
              <p role="status">…</p>
            )}
          </main>
        </div>
      </div>
      {editor && (
        <Editor table={editor.t} row={editor.r} close={() => show(undefined)} />
      )}
      {alert && document.querySelector("dialog[open]")
        ? createPortal(alert, document.querySelector("dialog[open]")!)
        : alert}
    </Context.Provider>
  );
}
createRoot(document.getElementById("root")!).render(
  isWidget ? <Widget /> : <Shell />,
);
