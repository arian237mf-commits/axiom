import { useState } from "react";
import { Plus, Trash2, Pencil } from "lucide-react";
import { catalog } from "../contracts/api";
import { useApp, Modal, Field, internal, type Row } from "../app/context";
export function Editor({
  table: t,
  row,
  close,
}: {
  table: string;
  row: Row;
  close: () => void;
}) {
  const { l, tr, run, state, prefs } = useApp();
  const fields = Object.entries(catalog[t].fields).filter(
    ([k]) => !internal.includes(k),
  );
  const [d, set] = useState<Row>(() =>
    Object.fromEntries(
      fields.map(([k, f]) => [
        k,
        row[k] ??
          (k === "timezone"
            ? prefs.timezone || "UTC"
            : f.kind === "date" && f.required
              ? state.today
              : f.kind === "bool"
                ? +["active", "hard", "fixed", "independent"].includes(k)
                : f.required && f.kind.includes("|")
                  ? f.kind.split("|")[0]
                  : null),
      ]),
    ),
  );
  return (
    <Modal title={l(t)} close={close}>
      <form
        className="form"
        onSubmit={async (e) => {
          e.preventDefault();
          if (await run("save", { table: t, id: row.id, data: d })) close();
        }}
      >
        {fields.map(([k, f]) => (
          <Field
            key={k}
            name={k}
            {...f}
            value={d[k]}
            onChange={(v) => set({ ...d, [k]: v })}
          />
        ))}
        <footer>
          <div id="dialog-error" />
          <button className="primary">{tr("ذخیره", "Save")}</button>
        </footer>
      </form>
    </Modal>
  );
}
export function Records({
  t,
  custom,
  filter,
  readonly = false,
}: {
  t: string;
  custom?: (r: Row) => React.ReactNode;
  filter?: (r: Row) => boolean;
  readonly?: boolean;
}) {
  const { l, tr, rows, edit, run, fmt, state } = useApp();
  const [q, set] = useState(""),
    [page, changePage] = useState<{
      offset: number;
      items: Row[];
      rev: number;
    }>();
  const offset = page?.rev === state.revision ? page.offset : 0;
  const next = async (o: number) => {
    if (!o) {
      changePage(undefined);
      return;
    }
    const v = await run("list", { table: t, offset: o }, true);
    if (v) changePage({ offset: o, items: v.items, rev: state.revision });
  };
  const items = (offset && page ? page.items : rows(t)).filter(
    (x) =>
      (!filter || filter(x)) &&
      JSON.stringify(x).toLowerCase().includes(q.toLowerCase()),
  );
  const writable = !catalog[t].internal && !readonly;
  return (
    <section>
      <div className="line">
        <h2>{l(t)}</h2>
        <span className="badge">{state.data[t]?.total ?? 0}</span>
        {rows(t).length > 5 && (
          <input
            className="short"
            type="search"
            aria-label={tr("فیلتر", "Filter")}
            placeholder={tr("فیلتر", "Filter")}
            value={q}
            onChange={(e) => set(e.target.value)}
          />
        )}
        {writable && (
          <button className="push" onClick={() => edit(t)}>
            <Plus />
            {tr("افزودن", "Add")}
          </button>
        )}
      </div>
      {!items.length && (
        <p className="empty">
          {tr("موردی برای نمایش نیست", "No entries to display")}
        </p>
      )}
      {items.map((r) => (
        <article key={r.id}>
          <div className="line">
            <strong dir="auto">
              {r.title ||
                r.front ||
                r.metric_name ||
                r.kind ||
                r.local_date ||
                r.id.slice(0, 8)}
            </strong>
            {r.status && <small>{l(r.status)}</small>}
            {r.due_date && <small>{fmt(r.due_date)}</small>}
            {writable && (
              <div className="push line">
                <button
                  aria-label={tr("ویرایش", "Edit")}
                  onClick={() => edit(t, r)}
                >
                  <Pencil />
                </button>
                <button
                  aria-label={tr("زباله‌دان", "Trash")}
                  onClick={async () =>
                    (await confirm(
                      tr("به زباله‌دان منتقل شود؟", "Move to trash?"),
                    )) && run("trash", { table: t, id: r.id })
                  }
                >
                  <Trash2 />
                </button>
              </div>
            )}
          </div>
          {custom?.(r)}
          <details>
            <summary>{tr("جزئیات", "Details")}</summary>
            <p>
              <small>{l("id")} · </small>
              <bdi>{r.id}</bdi>
            </p>
            {Object.entries(catalog[t].fields)
              .filter(([k]) => r[k] != null)
              .map(([k, f]) => (
                <p key={k}>
                  <small>{l(k)} · </small>
                  <bdi>
                    {f.kind.startsWith("@")
                      ? state.options[f.kind.slice(1)]?.find(
                          (x) => x.id === r[k],
                        )?.title || r[k]
                      : f.kind == "date"
                        ? fmt(r[k])
                        : String(r[k])}
                  </bdi>
                </p>
              ))}
          </details>
        </article>
      ))}
      {(state.data[t]?.total || 0) > 100 && (
        <footer>
          {offset > 0 && (
            <button onClick={() => next(offset - 100)}>
              {tr("قبلی", "Previous")}
            </button>
          )}
          <bdi>
            {offset + 1} – {Math.min(offset + 100, state.data[t].total)}
          </bdi>
          {offset + 100 < state.data[t].total && (
            <button onClick={() => next(offset + 100)}>
              {tr("بعدی", "Next")}
            </button>
          )}
        </footer>
      )}
    </section>
  );
}
