import { useRef, useState, useLayoutEffect } from "react";
import { type Row, useApp } from "../app/context";

// A fixed row height keeps scroll position independent of title length.
// The complete title and evidence stay available below the grid.
const height = 52,
  windowRows = 8,
  overscan = 3;
export default function ConceptGrid({
  items,
  select,
}: {
  items: Row[];
  select: (r: Row) => void;
}) {
  const { tr, l } = useApp();
  const body = useRef<HTMLDivElement>(null);
  const [scroll, setScroll] = useState(0);
  const [active, setActive] = useState(0);
  useLayoutEffect(() => {
    if (body.current) body.current.scrollTop = 0;
    setActive(0);
    setScroll(0);
  }, [items]);
  const start = Math.max(0, Math.floor(scroll / height) - overscan);
  const end = Math.min(items.length, start + windowRows + 2 * overscan + 1);
  const index = Math.min(active, items.length - 1);
  const current = items[index];
  if (!current) return null;
  const choose = (target: number) => {
    const i = Math.max(0, Math.min(items.length - 1, target));
    setActive(i);
    const el = body.current;
    if (!el) return;
    if (i * height < el.scrollTop) el.scrollTop = i * height;
    else if ((i + 1) * height > el.scrollTop + el.clientHeight)
      el.scrollTop = (i + 1) * height - el.clientHeight;
    setScroll(el.scrollTop);
  };
  return (
    <>
      <p>
        {tr(
          "با کلیدهای جهت حرکت کنید. برای باز کردن مسیر Enter را بزنید.",
          "Use the arrow keys to move. Press Enter for prerequisite details.",
        )}
      </p>
      <div
        className="conceptGrid"
        role="grid"
        aria-label={tr("جدول مفاهیم", "Concept table")}
        aria-rowcount={items.length + 1}
        aria-colcount={3}
        tabIndex={0}
        aria-activedescendant={
          index >= start && index < end ? "concept-" + current.id : undefined
        }
        onKeyDown={(e) => {
          const keys: Record<string, number> = {
            ArrowDown: index + 1,
            ArrowUp: index - 1,
            PageDown: index + windowRows,
            PageUp: index - windowRows,
            Home: 0,
            End: items.length - 1,
          };
          if (Object.hasOwn(keys, e.key)) {
            e.preventDefault();
            choose(keys[e.key]);
          } else if (e.key === "Enter") {
            e.preventDefault();
            select(current);
          }
        }}
      >
        <div role="row" aria-rowindex={1}>
          <strong role="columnheader">{tr("مفهوم", "Concept")}</strong>
          <strong role="columnheader">{l("level")}</strong>
          <strong role="columnheader">{tr("مرور", "Review")}</strong>
        </div>
        <div
          ref={body}
          role="rowgroup"
          onScroll={(e) => setScroll(e.currentTarget.scrollTop)}
          style={{ maxHeight: windowRows * height, overflowY: "auto" }}
        >
          <div
            role="presentation"
            style={{ height: items.length * height, position: "relative" }}
          >
            {items.slice(start, end).map((r, i) => (
              <div
                key={r.id}
                role="row"
                id={"concept-" + r.id}
                aria-rowindex={start + i + 2}
                aria-selected={index === start + i}
                onClick={(e) => {
                  choose(start + i);
                  e.currentTarget
                    .closest<HTMLElement>('[role="grid"]')
                    ?.focus({ preventScroll: true });
                }}
                style={{
                  position: "absolute",
                  top: (start + i) * height,
                  height,
                  width: "100%",
                }}
              >
                <span dir="auto" role="gridcell" title={r.title}>
                  {r.title}
                </span>
                <span role="gridcell">{r.level ?? "—"}</span>
                <span role="gridcell">{r.due ?? "—"}</span>
              </div>
            ))}
          </div>
        </div>
      </div>
      <div className="line">
        <b dir="auto">{current.title}</b>
        <button onClick={() => select(current)}>
          {tr("باز کردن مسیر", "Open path")}
        </button>
      </div>
    </>
  );
}
