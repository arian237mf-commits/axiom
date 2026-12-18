import { useState } from "react";
import { Modal, useApp, type Row } from "../app/context";
import { Upload, download } from "../components/Files";
import { catalog, fields } from "../contracts/api";
type Binding = {
  field: "area_id" | "resource_id";
  title: string;
  nodes: string[];
};
type Graph = {
  schema_version: 1;
  kind: "axiom.graph";
  nodes: Row[];
  edges: Row[];
  bindings?: Binding[];
};
function validateGraph(g: Graph) {
  if (
    g.kind !== "axiom.graph" ||
    g.schema_version !== 1 ||
    !Array.isArray(g.nodes) ||
    !Array.isArray(g.edges) ||
    !g.nodes.length ||
    g.nodes.length + g.edges.length > 30000 ||
    !Array.isArray(g.bindings ?? [])
  )
    throw Error("SCHEMA");
  const keys = new Set<string>();
  for (const n of g.nodes) {
    if (
      typeof n.key !== "string" ||
      !n.key.trim() ||
      keys.has(n.key) ||
      typeof n.title !== "string" ||
      !n.title.trim()
    )
      throw Error("SCHEMA");
    keys.add(n.key);
  }
  for (const e of g.edges)
    if (
      !keys.has(e.from) ||
      !keys.has(e.to) ||
      e.from === e.to ||
      !catalog.knowledge_edges.fields.edge_type.kind
        .split("|")
        .includes(e.edge_type)
    )
      throw Error("REFERENCE");
  const seen = new Set<string>();
  for (const ref of g.bindings ?? []) {
    if (
      !Array.isArray(ref.nodes) ||
      !ref.nodes.length ||
      typeof ref.title !== "string" ||
      !["area_id", "resource_id"].includes(ref.field)
    )
      throw Error("REFERENCE");
    for (const key of ref.nodes) {
      const id = ref.field + ":" + key;
      if (!keys.has(key) || seen.has(id)) throw Error("REFERENCE");
      seen.add(id);
    }
  }
  return g;
}

export default function GraphExchange() {
  const { tr, run, state, notify, busy } = useApp();
  const [include, setInclude] = useState(false);
  const [graph, setGraph] = useState<Graph>();
  const [selection, select] = useState<Record<number, string>>({});
  const [offset, move] = useState(0);
  const [refOffset, moveRefs] = useState(0);
  const [revision, remember] = useState<number>();
  const [template, configure] = useState("");
  const open = (g: Graph) => {
    setGraph(validateGraph(g));
    move(0);
    moveRefs(0);
    select({});
    remember(state.revision);
  };
  const refs = graph?.bindings ?? [];
  const count = graph ? graph.nodes.length + graph.edges.length : 0;
  const apply = async () => {
    if (!graph || revision !== state.revision) return;
    const links = new Map<string, Row>();
    refs.forEach(({ field, nodes }, i) => {
      if (selection[i])
        for (const key of nodes)
          links.set(key, { ...links.get(key), [field]: selection[i] });
    });
    const entries = [
      ...graph.nodes.map((x) => ({
        table: "knowledge_nodes",
        key: "$" + x.key,
        data: { ...fields("knowledge_nodes", x), ...links.get(x.key) },
      })),
      ...graph.edges.map((e) => ({
        table: "knowledge_edges",
        data: {
          ...fields("knowledge_edges", e),
          from_node_id: "$" + e.from,
          to_node_id: "$" + e.to,
        },
      })),
    ];
    if (await run("bulk", { entries })) setGraph(undefined);
  };
  return (
    <section>
      <div className="line">
        <button
          onClick={async () => {
            const g = await run(
              "graph_export",
              { include_references: include },
              true,
            );
            if (g) download("graph.json", g);
          }}
        >
          JSON ↓
        </button>
        <label>
          <input
            type="checkbox"
            checked={include}
            onChange={(e) => setInclude(e.target.checked)}
          />
          {tr(
            "عنوان حوزه و منبع برای تطبیق",
            "Include area and resource titles for mapping",
          )}
        </label>
        <Upload
          accept=".json"
          label={tr("وارد کردن با پیش‌نمایش", "Import with preview")}
          read={(s) => {
            try {
              open(JSON.parse(s));
            } catch {
              notify("INVALID_FILE");
            }
          }}
        />
      </div>
      <small>
        {tr(
          "ساختار، متن گره و رابطه‌ها صادر می‌شوند. فایل‌ها، مسیرها و سوابق ارزیابی صادر نمی‌شوند.",
          "Exports graph structure, node text and relationships. Excludes file attachments, paths and assessment histories.",
        )}
      </small>
      <details>
        <summary>{tr("قالب قابل ویرایش", "Editable template")}</summary>
        <p>
          {tr(
            "نمونه‌ای برای شروع است و سرفصل کامل نیست. برای هر مفهوم یک خط بنویسید. هر خط پیش‌نیاز خط بعد است.",
            "This starting example is an incomplete syllabus. Enter one concept per line. Each becomes the prerequisite for the next.",
          )}
        </p>
        <button
          onClick={() =>
            configure(
              tr("بردارها\nفضای برداری\nپایه", "Vectors\nVector spaces\nBasis"),
            )
          }
        >
          {tr("نمونهٔ جبر خطی", "Linear algebra example")}
        </button>
        <button
          onClick={() =>
            configure(tr("تابع\nحد\nپیوستگی", "Functions\nLimits\nContinuity"))
          }
        >
          {tr("نمونهٔ حسابان", "Calculus example")}
        </button>
        <label>
          {tr("مفاهیم قالب", "Template concepts")}
          <textarea
            value={template}
            onChange={(e) => configure(e.target.value)}
            rows={5}
          />
        </label>
        <button
          disabled={!template.trim()}
          onClick={() => {
            const nodes = template
              .split(/\r?\n/)
              .map((n) => n.trim())
              .filter(Boolean)
              .map((title, i) => ({ key: "n" + i, title, sort_order: i }));
            if (nodes.length > 15000) {
              notify("LIMIT");
              return;
            }
            open({
              schema_version: 1,
              kind: "axiom.graph",
              nodes,
              edges: nodes.slice(1).map((x, i) => ({
                from: nodes[i].key,
                to: x.key,
                edge_type: "prerequisite",
                required_level: 3,
                hard: 0,
              })),
            });
          }}
        >
          {tr("پیش‌نمایش قالب", "Preview template")}
        </button>
      </details>
      {graph && (
        <Modal
          title={tr("پیش‌نمایش", "Preview")}
          close={() => setGraph(undefined)}
        >
          <p>
            {tr("افزودن مفاهیم تازه", "Add new concepts")} ·{" "}
            {graph.nodes.length} / {tr("رابطه‌ها", "Edges")} ·{" "}
            {graph.edges.length}
          </p>
          {refs.length > 0 && (
            <>
              <p>
                {tr(
                  "برای هر عنوان یک پیوند محلی یا «بدون پیوند» را انتخاب کنید.",
                  "Choose a local match or explicitly leave each reference unlinked.",
                )}
              </p>
              {refs.slice(refOffset, refOffset + 10).map((ref, index) => {
                const i = index + refOffset;
                const table =
                  ref.field === "area_id" ? "life_areas" : "resources";
                return (
                  <label key={i}>
                    {ref.title} · {ref.nodes.length}
                    <select
                      aria-label={ref.title + " · " + (i + 1)}
                      value={selection[i] ?? "?"}
                      onChange={(e) =>
                        select({ ...selection, [i]: e.target.value })
                      }
                    >
                      <option value="?" disabled>
                        —
                      </option>
                      <option value="">
                        {tr("بدون پیوند", "Leave unlinked")}
                      </option>
                      {state.options[table]?.map((r: Row) => (
                        <option key={r.id} value={r.id}>
                          {r.title} · {r.id}
                        </option>
                      ))}
                    </select>
                  </label>
                );
              })}
              {refs.length > 10 && (
                <div className="line">
                  <button
                    disabled={!refOffset}
                    onClick={() => moveRefs(refOffset - 10)}
                  >
                    − 10
                  </button>
                  <span>
                    {refOffset + 1} / {refs.length}
                  </span>
                  <button
                    disabled={refOffset + 10 >= refs.length}
                    onClick={() => moveRefs(refOffset + 10)}
                  >
                    + 10
                  </button>
                </div>
              )}
            </>
          )}
          <pre>
            {JSON.stringify(
              [...graph.nodes, ...graph.edges].slice(offset, offset + 25),
              null,
              2,
            )}
          </pre>
          {count > 25 && (
            <div className="line">
              <button disabled={!offset} onClick={() => move(offset - 25)}>
                − 25
              </button>
              <span>
                {offset + 1} / {count}
              </span>
              <button
                disabled={offset + 25 >= count}
                onClick={() => move(offset + 25)}
              >
                + 25
              </button>
            </div>
          )}
          {revision !== state.revision && (
            <p role="alert">
              {tr(
                "داده‌ها تغییر کرده‌اند. پیش‌نمایش را دوباره باز کنید.",
                "Data changed. Reopen the preview.",
              )}
            </p>
          )}
          <button
            disabled={
              busy ||
              state.revision !== revision ||
              refs.some((_, i) => selection[i] === undefined)
            }
            onClick={apply}
          >
            {tr("تأیید ورود", "Confirm import")}
          </button>
        </Modal>
      )}
    </section>
  );
}
