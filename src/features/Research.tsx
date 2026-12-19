import { ExperimentComparison } from "./ExperimentComparison";
import { Field, useApp, type Row } from "../app/context";
import { FileLinks } from "./Academic";
import { download } from "../components/Files";
import { csv, Export, Tabs } from "../components/Tools";
import { Records } from "../components/Records";
import { Reading } from "./Learning";
import { useState } from "react";
function History({ table, id }: { table: string; id: string }) {
  const { run, tr, state } = useApp();
  const [view, show] = useState<Row>();
  return (
    <>
      <button
        onClick={async () => {
          if (view?.rev === state.revision) show(undefined);
          else {
            const entries = await run("history", { table, id }, true);
            if (entries) show({ entries, rev: state.revision });
          }
        }}
      >
        {tr("تاریخچه", "History")}
      </button>
      {view?.rev === state.revision && (
        <ol>
          {view?.entries.map((e: Row) => (
            <li key={e.revision_after}>
              <time>{new Date(e.at_ms).toLocaleString()}</time> · {e.action}
              <pre dir="ltr">{e.diff_json}</pre>
            </li>
          ))}
        </ol>
      )}
    </>
  );
}
export function Ideas() {
  const { state, tr, rows, run, edit } = useApp();
  async function convert(r: Row) {
    const early = r.eligible_review_date > state.today;
    if (
      early &&
      !(await confirm(
        tr(
          "پیش از پایان دوره انتظار تبدیل شود؟",
          "Convert before waiting period ends?",
        ),
      ))
    )
      return;
    if (
      !(await confirm(
        tr("این ایده به پروژه تبدیل شود؟", "Convert this idea to a project?"),
      ))
    )
      return;
    const activate = await confirm(
      tr(
        "اکنون فعال شود؟ لغو برای پیش‌نویس",
        "Activate now? Cancel creates a draft.",
      ),
    );
    await run("convert", { id: r.id, confirm: true, early, activate });
  }
  return (
    <>
      {state.idea_queue?.length > 0 && (
        <section>
          <h3>{tr("زمان بازنگری", "Due for reconsideration")}</h3>
          {state.idea_queue.map((r: Row) => (
            <div key={r.id}>
              <button onClick={() => edit("ideas", r)}>{r.title}</button> ·{" "}
              {r.priority} · {r.goals} <Reconsider row={r} />
            </div>
          ))}
        </section>
      )}
      <Records
        t="ideas"
        custom={(r) => (
          <>
            <p>{r.body_md}</p>
            <History table="ideas" id={r.id} />
            {!r.converted_project_id && r.status !== "archived" && (
              <Reconsider row={r} />
            )}
            {!r.converted_project_id && r.status !== "archived" && (
              <button onClick={() => convert(r)}>
                {tr("تبدیل به پروژه", "Convert to project")}
              </button>
            )}
          </>
        )}
      />
      <Records t="idea_links" />
      <Records t="idea_goals" />
      <Export t="ideas" data={rows("ideas")} />
    </>
  );
}
export function Projects() {
  const { rows, tr, edit } = useApp();
  return (
    <Tabs
      tabs={{
        projects: (
          <>
            <Records
              t="projects"
              custom={(r) => (
                <>
                  <History table="projects" id={r.id} />
                  <ProjectTools key={r.id} project={r} />
                  <button
                    disabled={r.status !== "active"}
                    onClick={() =>
                      edit("tasks", {
                        project_id: r.id,
                        title: r.next_action || "",
                        next_action: r.next_action,
                        goal_id: r.goal_id,
                        area_id: r.area_id,
                        status: "todo",
                      })
                    }
                  >
                    {tr("افزودن کار به پروژه", "Add project task")}
                  </button>
                  <button
                    onClick={() => edit("experiments", { project_id: r.id })}
                  >
                    + {tr("آزمایش", "Experiment")}
                  </button>
                </>
              )}
            />
            <Records t="project_dependencies" />
            <Export t="projects" data={rows("projects")} />
          </>
        ),
        experiments: (
          <>
            <Records
              t="experiments"
              custom={(r) => (
                <>
                  {" "}
                  <Failure experiment={r} />
                  <History table="experiments" id={r.id} />
                  <button
                    onClick={() =>
                      edit("experiment_results", { experiment_id: r.id })
                    }
                  >
                    + {tr("نتیجه", "Result")}
                  </button>
                </>
              )}
            />
            <Export t="experiments" data={rows("experiments")} />
          </>
        ),
        experiment_results: <ExperimentComparison />,
      }}
    />
  );
}
export function Journal() {
  const { tr, run, edit, l } = useApp();
  const [q, find] = useState(""),
    [date, choose] = useState(""),
    [results, list] = useState<Row[]>();
  async function journal() {
    const items = await run("journal", { q, date }, true);
    if (items) list(items);
    return items;
  }
  return (
    <>
      <section>
        <label>
          {tr("جست‌وجوی خصوصی", "Search private entries")}
          <input
            type="search"
            value={q}
            onChange={(e) => {
              find(e.target.value);
              list(undefined);
            }}
          />
        </label>
        <Field
          name="date"
          kind="date"
          value={date}
          onChange={(v) => {
            choose(v);
            list(undefined);
          }}
        />
        <button onClick={() => journal()}>{l("search")}</button>
        <button
          onClick={async () => {
            const rows = await journal();
            if (rows) download("journal.json", rows);
          }}
        >
          {tr("خروجی همهٔ موارد مطابق", "Export matching entries")} · JSON
        </button>
        {results && <p>{results.length}</p>}
        {results?.map((r) => (
          <button
            key={r.id}
            onClick={async () => {
              const row = await run(
                "record",
                { table: "journal_entries", id: r.id },
                true,
              );
              if (row) edit("journal_entries", row);
            }}
          >
            {r.local_date} · {r.title}
          </button>
        ))}
      </section>
      <p>
        {tr(
          "متن خصوصی در پشتیبان کامل ذخیره می‌شود.",
          "A full backup includes these private entries.",
        )}
      </p>
      <Reading t="journal_entries" />
    </>
  );
}
function ProjectTools({ project }: { project: Row }) {
  const { tr, l, run } = useApp();
  const [step, set] = useState(project.next_action || ""),
    [minutes, duration] = useState(25),
    [task, created] = useState("");
  async function report(format: string) {
    const data = await run("project_report", { id: project.id }, true);
    if (!data) return;
    const records = Object.entries(data).flatMap(([group, items]) =>
      (Array.isArray(items) ? items : [items]).flatMap((item: Row) =>
        Object.entries(item)
          .filter(([, v]) => v != null)
          .map(([field, value]) => ({
            group,
            id: item.id,
            field,
            value: String(value),
          })),
      ),
    );
    // Use indented Markdown literals, so evidence cannot inject links, images or HTML.
    const markdown = records
      .map(
        ({ group, id, field, value }) =>
          "    " +
          [group, id, field, value].join(" · ").replace(/\r\n?|\n/g, "\n    "),
      )
      .join("\n");
    download(
      "axiom-project." + format,
      format === "csv" ? csv(records) : "# AXIOM\n\n" + markdown,
    );
  }
  return (
    <>
      <p>
        {l(project.execution_state ?? "needs_decomposition")} ·{" "}
        {project.next_action}
      </p>
      {project.status === "active" ? (
        <details>
          <summary>
            {tr("شکستن پروژه به گام اجرایی", "Define an actionable step")}
          </summary>
          <p>
            {tr(
              "یک خروجی قابل مشاهده، یک کار کوچک و مدت لازم را تعیین کنید.",
              "Choose one observable output, its smallest next action and an estimate.",
            )}{" "}
            {project.milestone || project.outputs}
          </p>
          <Field
            name="next_action"
            value={step}
            onChange={(v) => set(v || "")}
          />
          <Field
            name="estimated_minutes"
            kind="positive"
            value={minutes}
            onChange={duration}
          />
          <button
            disabled={!step.trim() || !minutes}
            onClick={async () => {
              const id = await run("project_step", {
                id: project.id,
                step,
                minutes,
              });
              if (id) created(id);
            }}
          >
            {tr("ثبت در صف برنامه‌ریزی", "Queue for scheduling")}
          </button>
          {task && (
            <output>
              {l("tasks")} · {task}
            </output>
          )}
        </details>
      ) : (
        <p>
          {tr(
            "برای زمان‌بندی ابتدا در ویرایش، وضعیت را فعال کنید.",
            "Set status to active in Edit before scheduling work.",
          )}
        </p>
      )}
      <FileLinks owner="projects" id={project.id} />
      <div className="line">
        {["md", "csv"].map((f) => (
          <button key={f} onClick={() => report(f)}>
            {tr("گزارش پژوهش", "Research report")} ·{" "}
            {f === "md" ? "Markdown" : "CSV"}
          </button>
        ))}
      </div>
    </>
  );
}
function Failure({ experiment: r }: { experiment: Row }) {
  const { tr, state, run, l } = useApp();
  const [stop, halt] = useState(false),
    [schedule, queue] = useState(false),
    [saved, done] = useState(false);
  const [draft, set] = useState<Row>({
    id: r.id,
    hypothesis: r.hypothesis,
    performed: r.notes,
    observed_date: state.today,
    minutes: 25,
  });
  const prompts: Record<string, string> = {
    hypothesis: tr("فرضیه چه بود؟", "What was the hypothesis?"),
    performed: tr("چه آزمایشی انجام شد؟", "What experiment was performed?"),
    notes: tr("چه آموختم؟", "What was learned?"),
    stop_reason: tr("علت توقف چیست؟", "Why stop?"),
    next_action: tr("گام بعدی چیست؟", "What is the next action?"),
  };
  const field = (k: string, kind = "text", required = true) => (
    <Field
      key={k}
      name={k}
      kind={kind}
      required={required}
      value={draft[k]}
      onChange={(v) => set({ ...draft, [k]: v })}
    />
  );
  return (
    <details>
      <summary>
        {tr("ثبت شکست و آموخته‌ها", "Document failed experiment")}
      </summary>
      {saved ? (
        <p role="status">{tr("نتیجه ثبت شد", "Result recorded")}</p>
      ) : (
        <form
          className="form"
          onSubmit={async (e) => {
            e.preventDefault();
            const result = await run("failure", {
              ...draft,
              next_action: stop ? null : draft.next_action,
              stop_reason: stop ? draft.stop_reason : null,
              schedule: !stop && schedule,
            });
            if (result) done(true);
          }}
        >
          {["hypothesis", "performed", "notes"].map((k) => (
            <label className="full" key={k}>
              {prompts[k]}
              <textarea
                required
                value={draft[k] || ""}
                onChange={(e) => set({ ...draft, [k]: e.target.value })}
              />
            </label>
          ))}
          {field("observed_date", "date")}
          {field("metric_name")}
          {field("value", "number", false)}
          {field("unit")}
          {field("evidence_ref", "text", false)}
          <label>
            <input
              type="checkbox"
              checked={stop}
              onChange={(e) => halt(e.target.checked)}
            />
            {tr("توقف و تعلیق پروژه", "Stop and pause project")}
          </label>
          <label>
            {prompts[stop ? "stop_reason" : "next_action"]}
            <input
              required
              value={draft[stop ? "stop_reason" : "next_action"] || ""}
              onChange={(e) =>
                set({
                  ...draft,
                  [stop ? "stop_reason" : "next_action"]: e.target.value,
                })
              }
            />
          </label>
          {!stop && (
            <label>
              <input
                type="checkbox"
                checked={schedule}
                onChange={(e) => queue(e.target.checked)}
              />
              {tr("ثبت کار برای پروژه فعال", "Create task for active project")}
            </label>
          )}
          {!stop && schedule && field("minutes", "positive")}
          <button className="primary">{l("save")}</button>
        </form>
      )}
    </details>
  );
}
function Reconsider({ row: r }: { row: Row }) {
  const { state, tr, run, l, edit } = useApp();
  const after = new Date(state.today + "T12:00:00Z");
  after.setUTCDate(
    after.getUTCDate() + Math.max(1, state.settings.idea_days ?? 7),
  );
  const [day, date] = useState(after.toISOString().slice(0, 10));
  return (
    <details>
      <summary>
        {tr("بررسی و تعویق", "Evaluate and defer")} · {r.eligible_review_date} ·{" "}
        {r.priority && l(r.priority)}
      </summary>
      {["relevance", "value", "cost", "prerequisite", "experiment"].map(
        (key) => (
          <p key={key}>
            {l(key)} · {r[key] ?? "—"}
          </p>
        ),
      )}
      <button onClick={() => edit("ideas", r)}>
        {tr("ثبت ارزیابی و اولویت", "Review criteria and priority")}
      </button>
      <button onClick={() => edit("idea_goals", { idea_id: r.id })}>
        {tr("پیوند به هدف", "Link goal")}
      </button>
      <Field
        name="eligible_review_date"
        kind="date"
        value={day}
        onChange={date}
      />
      <button
        disabled={!day || day <= state.today}
        onClick={() => run("defer_idea", { id: r.id, date: day })}
      >
        {tr("تعویق بدون ایجاد کار", "Defer without creating work")}
      </button>
    </details>
  );
}
