import { useApp, type Row } from "../app/context";
import { Export, Tabs } from "../components/Tools";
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
  const { state, tr, rows, run } = useApp();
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
      <Records
        t="ideas"
        custom={(r) => (
          <>
            <p>{r.body_md}</p>
            <History table="ideas" id={r.id} />
            {!r.converted_project_id && (
              <button onClick={() => convert(r)}>
                {tr("تبدیل به پروژه", "Convert to project")}
              </button>
            )}
          </>
        )}
      />
      <Records t="idea_links" />
      <Export t="ideas" data={rows("ideas")} />
    </>
  );
}
export function Projects() {
  const { rows, tr, edit } = useApp();
  const groups = new Map<string, Row[]>();
  for (const r of rows("experiment_results")) {
    const k = r.metric_name + " · " + r.unit;
    groups.set(k, [...(groups.get(k) || []), r]);
  }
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
                  <p>
                    {r.next_action ||
                      tr("نیاز به تعیین اقدام بعدی", "Needs decomposition")}
                  </p>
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
                <button
                  onClick={() =>
                    edit("experiment_results", { experiment_id: r.id })
                  }
                >
                  + {tr("نتیجه", "Result")}
                </button>
              )}
            />
            <Export t="experiments" data={rows("experiments")} />
          </>
        ),
        experiment_results: (
          <>
            <Records t="experiment_results" />
            {[...groups].map(([k, data]) => (
              <section key={k}>
                <h2>{k}</h2>
                <table>
                  <thead>
                    <tr>
                      <th>{tr("آزمایش", "Experiment")}</th>
                      <th>{tr("مقدار", "Value")}</th>
                      <th>{tr("اندازه مطلق", "Magnitude")}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {data.map((r) => (
                      <tr key={r.id}>
                        <td>
                          {
                            rows("experiments").find(
                              (e) => e.id === r.experiment_id,
                            )?.title
                          }
                        </td>
                        <td>{r.value ?? "—"}</td>
                        <td>
                          {r.value != null && (
                            <progress
                              value={Math.abs(r.value)}
                              max={Math.max(
                                ...data.map((x) => Math.abs(x.value)),
                                0.000001,
                              )}
                            />
                          )}
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </section>
            ))}
            <Export t="results" data={rows("experiment_results")} />
          </>
        ),
      }}
    />
  );
}
export function Journal() {
  const { tr } = useApp();
  return (
    <>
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
