import { useState } from "react";
import { type Row, useApp } from "../app/context";
import { Records } from "../components/Records";
import { Export } from "../components/Tools";

type Observation = {
  experiment: Row;
  result: Row;
  project: string;
  resource?: string;
};

// Match the identity used by the report service. A missing dataset is not a shared dataset.
function seriesKey({ experiment: e, result: r }: Observation) {
  if (
    !e.dataset_ref?.trim() ||
    !r.metric_name?.trim() ||
    !r.unit?.trim() ||
    !Number.isFinite(r.value)
  )
    return null;
  return JSON.stringify([e.project_id, e.dataset_ref, r.metric_name, r.unit]);
}
function MetricChart({ observations }: { observations: Observation[] }) {
  const { tr } = useApp();
  const groups = new Map<string, Observation[]>();
  for (const row of observations) {
    const key = seriesKey(row);
    if (key) groups.set(key, [...(groups.get(key) ?? []), row]);
  }
  return (
    <>
      {[...groups].map(([key, values]) => {
        const max = Math.max(...values.map((x) => Math.abs(x.result.value)), 0);
        const { experiment: e, result: r, project } = values[0];
        return (
          <section key={key}>
            <h3>
              {project} · {e.dataset_ref} · {r.metric_name} ({r.unit})
            </h3>
            <table>
              <thead>
                <tr>
                  <th>{tr("آزمایش", "Experiment")}</th>
                  <th>{tr("مقدار", "Value")}</th>
                  <th>{tr("اندازه مطلق", "Magnitude")}</th>
                </tr>
              </thead>
              <tbody>
                {values.map(({ experiment, result }) => (
                  <tr key={result.id}>
                    <th scope="row">
                      {experiment.title} · <bdi>{result.observed_date}</bdi>
                    </th>
                    <td>
                      <bdi>{result.value}</bdi>
                    </td>
                    <td>
                      <progress
                        aria-label={experiment.title}
                        value={Math.abs(result.value)}
                        max={max || 1}
                      />
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </section>
        );
      })}
    </>
  );
}

function Detail({ items }: { items: Observation[] }) {
  const { tr, l } = useApp();
  const keys = items.map(seriesKey);
  const compatible =
    items.length > 1 && keys[0] && keys.every((k) => k === keys[0]);
  const fields: [string, (x: Observation) => unknown][] = [
    [l("project_id"), (x) => x.project],
    ...[
      "hypothesis",
      "model_version",
      "dataset_ref",
      "parameters_json",
      "seed",
      "hardware",
      "baseline_ref",
      "status",
      "notes",
    ].map((k): [string, (x: Observation) => unknown] => [
      l(k),
      (x) => x.experiment[k],
    ]),
    ...[
      "observed_date",
      "metric_name",
      "value",
      "unit",
      "outcome",
      "evidence_ref",
      "notes",
      "next_action",
    ].map((k): [string, (x: Observation) => unknown] => [
      k === "notes" ? tr("یادداشت نتیجه", "Result notes") : l(k),
      (x) => (k === "outcome" ? l(x.result.outcome) : x.result[k]),
    ]),
    [l("resource_id"), (x) => x.resource],
    [l("experiment_id"), (x) => x.experiment.id],
    [tr("شناسه نتیجه", "Result ID"), (x) => x.result.id],
  ];
  return (
    <>
      <div
        role="region"
        tabIndex={0}
        aria-label={tr("مقایسه آزمایش‌ها", "Experiment comparison")}
        style={{ overflowX: "auto" }}
      >
        <table className="experiment-comparison">
          <thead>
            <tr>
              <th>{tr("ویژگی", "Field")}</th>
              {items.map((x) => (
                <th scope="col" key={x.result.id}>
                  {x.experiment.title}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {fields.map(([k, read]) => (
              <tr key={k}>
                <th scope="row">{k}</th>
                {items.map((x) => (
                  <td key={x.result.id}>
                    <bdi>{String(read(x) ?? "—")}</bdi>
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {compatible ? (
        <MetricChart observations={items} />
      ) : (
        items.length > 1 && (
          <p role="status">
            {tr(
              "برای نمودار، مقدار عددی، پروژه، مجموعه‌داده، معیار و واحد مشترک لازم است. فقط جزئیات نمایش داده می‌شود.",
              "Chart unavailable. Numeric values must share a project, dataset, metric and unit. Showing details only.",
            )}
          </p>
        )
      )}
    </>
  );
}

export function ExperimentComparison() {
  const { state, rows, run, busy, tr } = useApp();
  const [selection, setSelection] = useState<{
    revision: number;
    items: Observation[];
  }>();
  const items = selection?.revision === state.revision ? selection.items : [];
  const replace = (items: Observation[]) =>
    setSelection({ revision: state.revision, items });
  const experiments = new Map(rows("experiments").map((e) => [e.id, e]));
  const projectName = (e: Row) =>
    state.options.projects?.find((x) => x.id === e.project_id)?.title ||
    e.project_id;
  const results = rows("experiment_results");
  const recent = results.flatMap((result) => {
    const experiment = experiments.get(result.experiment_id);
    if (!experiment) return [];
    return [{ result, experiment, project: projectName(experiment) }];
  });
  async function toggle(result: Row) {
    const next = items.filter((x) => x.result.id !== result.id);
    if (next.length !== items.length) return replace(next);
    if (items.length >= 4) return;
    const experiment =
      experiments.get(result.experiment_id) ??
      (await run(
        "record",
        { table: "experiments", id: result.experiment_id },
        true,
      ));
    if (!experiment) return;
    const resource = result.resource_id
      ? await run(
          "record",
          { table: "resources", id: result.resource_id },
          true,
        )
      : undefined;
    if (result.resource_id && !resource) return;
    replace([
      ...items,
      {
        result,
        experiment,
        project: projectName(experiment),
        resource: resource && resource.title + " · " + resource.id,
      },
    ]);
  }
  return (
    <>
      <section>
        <div className="line">
          <h2>{tr("مقایسه آزمایش‌ها", "Experiment comparison")}</h2>
          <span className="badge">{items.length} / 4</span>
          {items.length > 0 && (
            <button
              className="push"
              disabled={busy}
              onClick={() => replace([])}
            >
              {tr("پاک کردن انتخاب", "Clear selection")}
            </button>
          )}
        </div>
        <p>
          {tr(
            "از صفحه‌های مختلف تا چهار نتیجه برگزینید. تغییر داده‌ها انتخاب را پاک می‌کند.",
            "Select up to four results across pages. Changes to saved data clear the selection.",
          )}
        </p>
        {items.length > 0 && <Detail items={items} />}
      </section>
      <Records
        t="experiment_results"
        custom={(r) => {
          const selected = items.some((x) => x.result.id === r.id);
          return (
            <div className="line">
              <span>
                {experiments.get(r.experiment_id)?.title ||
                  state.options.experiments?.find(
                    (x) => x.id === r.experiment_id,
                  )?.title ||
                  r.experiment_id}
              </span>
              <bdi>
                {r.observed_date} · {r.value ?? "—"} {r.unit}
              </bdi>
              <button
                aria-pressed={selected}
                disabled={busy || (!selected && items.length >= 4)}
                onClick={() => toggle(r)}
              >
                {tr("مقایسه", "Compare")}
              </button>
            </div>
          );
        }}
      />
      {!items.length && recent.some((x) => seriesKey(x)) && (
        <>
          <h2>
            {tr(
              "اندازه‌گیری‌های عددی با دادهٔ مشخص در صفحهٔ اول نتایج و آزمایش‌ها",
              "Numeric observations with a dataset on the first results and experiments pages",
            )}
          </h2>
          <MetricChart observations={recent} />
        </>
      )}
      <Export t="results" data={results} />
    </>
  );
}
