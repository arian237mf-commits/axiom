import {
  ReactFlow,
  Controls,
  MiniMap,
  Background,
  MarkerType,
  type Node,
  useNodesState,
} from "@xyflow/react";
import "@xyflow/react/dist/style.css";
import ConceptGrid from "./ConceptGrid";
import ELK from "elkjs/lib/elk-api";
import workerUrl from "elkjs/lib/elk-worker.min.js?url";
import { useState, useEffect, useMemo } from "react";
import { useApp, type Row } from "../app/context";
type Point = { x: number; y: number };
// One bounded entry, containing only structural IDs and geometry. Any topology
// or input order change invalidates the positions. Never cache evidence or text.
let priorLayout: { key: string; points: Point[] } | undefined;
function Slice({
  items,
  render,
  caption,
}: {
  items: Row[];
  render: (r: Row, i: number) => React.ReactNode;
  caption: string;
}) {
  const { tr } = useApp();
  const [cursor, move] = useState(0);
  const [source, reset] = useState(items);
  if (source !== items) {
    reset(items);
    move(0);
  }
  const controls = items.length > 25 && (
    <div className="line">
      <button
        aria-label={caption + " " + tr("قبلی", "Previous")}
        disabled={!cursor}
        onClick={() => move(cursor - 25)}
      >
        − 25
      </button>
      <span aria-live="polite">
        {caption} · {cursor + 1} – {Math.min(items.length, cursor + 25)} /{" "}
        {items.length}
      </span>
      <button
        aria-label={caption + " " + tr("بعدی", "Next")}
        disabled={cursor + 25 >= items.length}
        onClick={() => move(cursor + 25)}
      >
        + 25
      </button>
    </div>
  );
  return (
    <>
      {controls}
      {items.slice(cursor, cursor + 25).map(render)}
    </>
  );
}

function Ancestry({
  detail,
  jump,
}: {
  detail: Row;
  jump: (title: string) => void;
}) {
  const { tr } = useApp();
  const [openOnly, restrict] = useState(false),
    [search, set] = useState("");
  const rows = useMemo(
    () =>
      detail.ordered.filter(
        (p: Row) =>
          (!openOnly || (p.level ?? -1) < p.required) &&
          p.title.toLowerCase().includes(search.trim().toLowerCase()),
      ),
    [detail, openOnly, search],
  );
  return (
    <section>
      <h3>
        {tr("تمام پیش‌نیازها", "All prerequisites")} · {detail.path.length}
      </h3>
      <Slice
        items={detail.next}
        caption={tr("آماده برای بررسی", "Ready to explore")}
        render={(p) => (
          <button key={p.id} onClick={() => jump(p.title)}>
            {tr("پیش‌نیاز بعدی", "Next prerequisite")} · {p.title}
          </button>
        )}
      />
      {detail.path.length > 0 && (
        <div className="line">
          <input
            type="search"
            value={search}
            onChange={(e) => set(e.target.value)}
            aria-label={tr("جست‌وجوی مسیر", "Search prerequisites")}
            placeholder={tr("جست‌وجوی مسیر", "Search prerequisites")}
          />
          <label>
            <input
              type="checkbox"
              checked={openOnly}
              onChange={(e) => restrict(e.target.checked)}
            />
            {tr("فقط پیش‌نیازهای ناقص", "Only unmet prerequisites")}
          </label>
          <span>
            {rows.length} / {detail.path.length}
          </span>
        </div>
      )}
      <Slice
        caption={tr("مسیر", "Path")}
        items={rows}
        render={(p) => (
          <p key={p.id}>
            {p.title} · {p.level ?? "—"} / {p.required}{" "}
            {(p.level ?? -1) < p.required &&
              tr("نیاز به بررسی", "Needs review")}
          </p>
        )}
      />
      <h3>
        {tr("تاریخچه", "History")} · {detail.history.length}
      </h3>
      <Slice
        caption={tr("شواهد", "Evidence")}
        items={detail.history}
        render={(h, i) => (
          <p key={i}>
            {h.effective_date} · {h.title} ·{" "}
            {h.verified ? h.claimed_level : tr("خوداظهاری", "Self-report")} ·{" "}
            {h.notes}
          </p>
        )}
      />
    </section>
  );
}
export default function Atlas() {
  const { state, tr, l, edit, run, notify } = useApp(),
    [expanded, expand] = useState<Row>(),
    [dueOnly, due] = useState(false),
    {
      nodes: all,
      edges: links,
      total,
      offset,
    } = expanded?.revision === state.revision ? expanded : state.atlas;
  const [detail, inspect] = useState<Row>();
  const [query, filter] = useState(""),
    [collapsed, hide] = useState<string[]>([]),
    [area, choose] = useState(""),
    [level, select] = useState("");
  const [nodes, setNodes, change] = useNodesState<Node>([]);
  const [force, layout] = useState(0);
  const [table, showTable] = useState(false);
  const toggleDetail = async (k: Row) => {
    if (detail?.id === k.id && detail?.rev === state.revision)
      inspect(undefined);
    else {
      const d = await run("path_for", { id: k.id }, true);
      if (d) inspect({ ...d, id: k.id, rev: state.revision });
    }
  };
  const jump = (title: string) => {
    choose("");
    select("");
    due(false);
    void loadPage(0, title);
  };
  const data: Row[] = useMemo(() => {
    const hidden = new Set<string>();
    const visit = (id: string) => {
      if (hidden.has(id)) return;
      hidden.add(id);
      links
        .filter((e: Row) => e.from_node_id === id)
        .forEach((e: Row) => visit(e.to_node_id));
    };
    collapsed.forEach(visit);
    return all.filter(
      (n: Row) =>
        (!hidden.has(n.id) || collapsed.includes(n.id)) &&
        (!dueOnly || (n.due && n.due <= state.today)) &&
        (!area || n.area_id === area) &&
        (!level || String(n.level ?? "?") === level) &&
        n.title.toLowerCase().includes(query.toLowerCase()),
    );
  }, [all, links, query, collapsed, area, level, dueOnly, state.today]);
  const edges = useMemo(() => {
    const ids = new Set(data.map((x) => x.id));
    return links
      .filter((x: Row) => ids.has(x.from_node_id) && ids.has(x.to_node_id))
      .map((e: Row) => ({
        id: e.id,
        source: e.from_node_id,
        target: e.to_node_id,
        label: l(e.edge_type),
        markerEnd: { type: MarkerType.ArrowClosed },
      }));
  }, [links, data]);
  useEffect(() => {
    if (table || !data.length) {
      setNodes([]);
      return;
    }
    const key = JSON.stringify([
      data.map((n) => n.id),
      edges.map((e: Row) => [e.id, e.source, e.target]),
    ]);
    const place = (points: Point[]) =>
      setNodes(
        data.map((x, i) => ({
          id: x.id,
          position: {
            x: (!force ? x.x : null) ?? points[i].x,
            y: (!force ? x.y : null) ?? points[i].y,
          },
          data: { label: x.title + " · " + (x.level ?? "—") },
          style: {
            color: "var(--ink)",
            background: "var(--card)",
            border: "1px solid var(--accent)",
            width: 170,
          },
        })),
      );
    if (
      !force &&
      data.every((x) => Number.isFinite(x.x) && Number.isFinite(x.y))
    ) {
      place(data.map((x) => ({ x: x.x, y: x.y })));
      return;
    }
    if (!force && priorLayout?.key === key) {
      place(priorLayout.points);
      return;
    }
    setNodes([]);
    const elk = new ELK({ workerUrl });
    let alive = true;
    elk
      .layout({
        id: "root",
        layoutOptions: {
          "elk.algorithm": "layered",
          "elk.direction": "DOWN",
          "elk.layered.spacing.nodeNodeBetweenLayers": "75",
        },
        children: data.map((x) => ({ id: x.id, width: 170, height: 70 })),
        edges: edges.map((e: Row) => ({
          id: e.id,
          sources: [e.source],
          targets: [e.target],
        })),
      })
      .then((graph) => {
        if (!alive) return;
        const result = new Map(
          graph.children!.map((n) => [n.id, { x: n.x!, y: n.y! }]),
        );
        const points = data.map((n) => result.get(n.id)!);
        priorLayout = { key, points };
        place(points);
      })
      .catch(() => {
        if (alive) notify("ELK");
      });
    return () => {
      alive = false;
      elk.terminateWorker();
    };
  }, [data, edges, force, table]);
  const loadPage = async (n: number, q: string) => {
    const page = await run("atlas_page", { offset: n, q }, true);
    if (page) {
      expand({ ...page, q, revision: state.revision });
      hide([]);
      inspect(undefined);
      filter(q);
    }
  };
  return (
    <section>
      <div className="line">
        <input
          type="search"
          placeholder={tr("جست‌وجوی مفهوم", "Find a concept")}
          value={query}
          onChange={(e) => filter(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter" && !e.nativeEvent.isComposing)
              void loadPage(0, query);
          }}
        />
        <select
          aria-label={l("areas")}
          value={area}
          onChange={(e) => choose(e.target.value)}
        >
          <option value="">{l("areas")}</option>
          {state.options.life_areas?.map((x) => (
            <option key={x.id} value={x.id}>
              {x.title}
            </option>
          ))}
        </select>
        <select
          aria-label={l("level")}
          value={level}
          onChange={(e) => select(e.target.value)}
        >
          <option value="">{l("level")}</option>
          {["?", 0, 1, 2, 3, 4, 5].map((v) => (
            <option key={v}>{v}</option>
          ))}
        </select>
        <button onClick={() => loadPage(0, query)}>
          {tr("جست‌وجوی کل اطلس", "Search full atlas")}
        </button>
        <button
          disabled={!offset}
          onClick={() => loadPage(Math.max(0, offset - 500), expanded?.q ?? "")}
        >
          − 500
        </button>
        <button
          disabled={offset + 500 >= total}
          onClick={() => loadPage(offset + 500, expanded?.q ?? "")}
        >
          + 500
        </button>
        <label>
          <input
            type="checkbox"
            checked={dueOnly}
            onChange={(e) => due(e.target.checked)}
          />
          {tr("مرور موعددار", "Due for review")}
        </label>
        <button
          aria-pressed={table}
          onClick={() => {
            inspect(undefined);
            showTable(!table);
          }}
        >
          {table
            ? tr("نمای گراف", "Graph view")
            : tr("نمای جدول", "Table view")}
        </button>
        <button disabled={table} onClick={() => layout(force + 1)}>
          {tr("چیدمان خودکار", "Auto layout")}
        </button>
        <button onClick={() => edit("knowledge_nodes")}>
          + {l("knowledge_nodes")}
        </button>
      </div>
      <small>
        {data.length} / {total} ·{" "}
        {tr(
          "دوبار کلیک برای جمع‌کردن شاخه، کشیدن برای ذخیره موقعیت",
          "Double click to collapse branch, drag to save position",
        )}
      </small>
      {table && (
        <>
          <ConceptGrid items={data} select={toggleDetail} />
          {detail?.rev === state.revision &&
            detail &&
            data.some((r) => r.id === detail.id) && (
              <article>
                <h3>{data.find((r) => r.id === detail.id)?.title}</h3>
                <Ancestry detail={detail} jump={jump} />
              </article>
            )}
        </>
      )}
      {!table && data.length > 0 && (
        <div dir="ltr" style={{ height: 440 }}>
          <ReactFlow
            nodes={nodes}
            edges={edges}
            fitView
            onNodesChange={change}
            onNodeDoubleClick={(_, x) =>
              hide(
                collapsed.includes(x.id)
                  ? collapsed.filter((k) => k !== x.id)
                  : [...collapsed, x.id],
              )
            }
            onNodeDragStop={(_, x) => {
              layout(0);
              void run("save", {
                table: "knowledge_nodes",
                id: x.id,
                data: x.position,
              });
            }}
            nodesConnectable={false}
            deleteKeyCode={null}
          >
            <Controls />
            <MiniMap />
            <Background />
          </ReactFlow>
        </div>
      )}
      {!table && (
        <Slice
          items={data}
          caption={tr("فهرست مفاهیم", "Concept list")}
          render={(k) => {
            const missing = links
              .filter(
                (e: Row) =>
                  e.to_node_id === k.id && e.edge_type === "prerequisite",
              )
              .map((e: Row) => {
                const source = all.find((x: Row) => x.id === e.from_node_id);
                return (source?.level ?? -1) < (e.required_level ?? 3)
                  ? source?.title || "?"
                  : "";
              })
              .filter(Boolean);
            return (
              <article key={k.id}>
                <button onClick={() => edit("knowledge_nodes", k)}>
                  {k.title} · {k.level ?? "—"}
                </button>
                <small>
                  {k.effective_date}{" "}
                  {k.stale === 1 && tr("شاهد قدیمی", "Older evidence")} ·{" "}
                  {tr("جلسه", "Sessions")} {k.sessions} · {tr("مرور", "Review")}{" "}
                  {k.due || "—"} · {tr("آخرین مرور", "Last review")}{" "}
                  {k.last_review || "—"} ·{" "}
                  {missing.length
                    ? tr("پیش‌نیازهای باز", "Open prerequisites") +
                      " · " +
                      missing.join("، ")
                    : tr(
                        "در نمای فعلی مانعی دیده نشد",
                        "No blocker in this view",
                      )}
                </small>
                <button onClick={() => toggleDetail(k)}>
                  {tr("مسیر کامل و شواهد", "Full prerequisites and evidence")}
                </button>
                {detail?.id === k.id && detail?.rev === state.revision && (
                  <Ancestry detail={detail} jump={jump} />
                )}
              </article>
            );
          }}
        />
      )}
    </section>
  );
}
