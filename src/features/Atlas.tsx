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
import ELK from "elkjs/lib/elk-api";
import workerUrl from "elkjs/lib/elk-worker.min.js?url";
import { useState, useEffect, useMemo } from "react";
import { useApp, type Row } from "../app/context";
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
    if (!data.length) {
      setNodes([]);
      return;
    }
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
        if (alive)
          setNodes(
            data.map((x, i) => ({
              id: x.id,
              position: {
                x: (!force ? x.x : null) ?? graph.children![i].x!,
                y: (!force ? x.y : null) ?? graph.children![i].y!,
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
      })
      .catch(() => {
        if (alive) notify("ELK");
      });
    return () => {
      alive = false;
      elk.terminateWorker();
    };
  }, [data, edges, force]);
  const loadPage = async (n: number, q: string) => {
    const page = await run("atlas_page", { offset: n, q }, true);
    if (page) {
      expand({ ...page, q, revision: state.revision });
      hide([]);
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
        <button onClick={() => layout(force + 1)}>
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
      {data.length > 0 && (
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
      {data.map((k) => {
        const missing = links
          .filter(
            (e: Row) => e.to_node_id === k.id && e.edge_type === "prerequisite",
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
                : tr("در نمای فعلی مانعی دیده نشد", "No blocker in this view")}
            </small>
            <button
              onClick={async () => {
                if (detail?.id === k.id) inspect(undefined);
                else {
                  const d = await run("path_for", { id: k.id }, true);
                  if (d) inspect({ ...d, id: k.id, rev: state.revision });
                }
              }}
            >
              {tr("مسیر کامل و شواهد", "Full prerequisites and evidence")}
            </button>
            {detail?.id === k.id && detail?.rev === state.revision && (
              <section>
                <h3>
                  {tr("تمام پیش‌نیازها", "All prerequisites")} ·{" "}
                  {detail?.path.length}
                </h3>
                {detail?.next.map((p: Row) => (
                  <button key={p.id} onClick={() => loadPage(0, p.title)}>
                    {tr("پیش‌نیاز بعدی", "Next prerequisite")} · {p.title}
                  </button>
                ))}
                {detail?.ordered.map((p: Row) => (
                  <p key={p.id}>
                    {p.title} · {p.level ?? "—"} / {p.required}{" "}
                    {(p.level ?? -1) < p.required &&
                      tr("نیاز به بررسی", "Needs review")}
                  </p>
                ))}
                <h3>
                  {tr("تاریخچه", "History")} · {detail?.history.length}
                </h3>
                {detail?.history.map((h: Row, i: number) => (
                  <p key={i}>
                    {h.effective_date} · {h.title} ·{" "}
                    {h.verified
                      ? h.claimed_level
                      : tr("خوداظهاری", "Self-report")}{" "}
                    · {h.notes}
                  </p>
                ))}
              </section>
            )}
          </article>
        );
      })}
    </section>
  );
}
