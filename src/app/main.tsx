import { useState, useEffect, useRef } from "react";
import { isWidget, Widget, useNative } from "./native";
import { createPortal } from "react-dom";
import { message } from "../locales/errors";
import { createRoot } from "react-dom/client";
import "@fontsource-variable/vazirmatn";
import "../styles/main.css";
import { Menu, Settings2, CheckCheck } from "lucide-react";
import { api, stateSchema, type State } from "../contracts/api";
import { Context, label, optionsFor, type Row } from "./context";
import { Settings } from "../features/Settings";
import { Editor } from "../components/Records";
import mark from "../assets/mark.svg";
import { Target } from "lucide-react";
import { Goals } from "../features/Plans";
import { Route } from "lucide-react";
import { Roadmap } from "../features/Plans";
import { CalendarCheck } from "lucide-react";
import { Today } from "../features/Execution";
import { CalendarDays } from "lucide-react";
import { Calendar } from "../features/Execution";
import { Network } from "lucide-react";
import { Knowledge } from "../features/Learning";
import { BookOpen } from "lucide-react";
import { Study } from "../features/Learning";
import { LanguagesIcon } from "lucide-react";
import { Languages } from "../features/Learning";
import { Library } from "lucide-react";
import { Resources } from "../features/Learning";
import { Lightbulb } from "lucide-react";
import { Ideas } from "../features/Research";
import { FlaskConical } from "lucide-react";
import { Projects } from "../features/Research";
import { NotebookPen } from "lucide-react";
import { Journal } from "../features/Research";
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
  ideas: { icon: Lightbulb, page: Ideas, tables: ["ideas", "idea_links"] },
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
const current = () =>
  Object.hasOwn(routes, location.hash.slice(2))
    ? location.hash.slice(2)
    : "dashboard";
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
          <main>
            {state.demo && <p className="danger">DEMO · محیط نمونه</p>}
            <h1>{label(route, fa)}</h1>
            {state.route === route ? (
              <Page key={route} />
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
