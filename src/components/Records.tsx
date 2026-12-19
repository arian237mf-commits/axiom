import { useEffect, useState } from "react";
import { Plus, Trash2, Pencil } from "lucide-react";
import { api, catalog } from "../contracts/api";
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
  const [reason, explain] = useState("");
  const fields = Object.entries(catalog[t].fields).filter(
    ([k]) =>
      !internal.includes(k) &&
      !(
        t === "journal_entries" &&
        ["mood", "energy"].includes(k) &&
        prefs["journal_" + k] === 0
      ) &&
      !(
        t === "study_sessions" &&
        row.focus_session_id &&
        ["local_date", "start", "timezone", "duration_seconds"].includes(k)
      ) &&
      k !== "paused_anchor" &&
      (t !== "recurrence_rules" || !row.id || k === "title"),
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
              : f.kind === "bool" && k !== "independent"
                ? +["active", "hard", "fixed"].includes(k)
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
          if (
            await run("save", {
              table: t,
              id: row.id,
              data: d,
              correction_reason: reason || undefined,
            })
          )
            close();
        }}
      >
        {t === "recurrence_rules" && row.id && (
          <p>
            {tr(
              "برای ویرایش الگو از مدیریت تکرار استفاده کنید.",
              "Use Manage recurrence to edit dates, frequency or duration.",
            )}
          </p>
        )}
        {t === "assessments" && row.id && (
          <label>
            {tr("دلیل اصلاح آزمون", "Assessment correction reason")}
            <input value={reason} onChange={(e) => explain(e.target.value)} />
          </label>
        )}
        {t === "assessments" && (
          <p>
            {tr(
              "سطح CEFR را فقط بر پایهٔ آزمون معتبر با منبع و معیار وارد کنید. سطح شخصی در بخش مهارت ثبت می‌شود.",
              "Enter CEFR only for a valid assessment with a source and rubric. Record self-reports under skills.",
            )}
          </p>
        )}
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
  taskView,
  readonly = false,
}: {
  t: string;
  custom?: (r: Row) => React.ReactNode;
  taskView?: { bucket: string; area: string };
  filter?: (r: Row) => boolean;
  readonly?: boolean;
}) {
  const { l, tr, rows, edit, fmt, state, notify, run } = useApp();
  const [q, set] = useState("");
  const [cursor, changePage] = useState({ key: "", offset: 0 });
  const [result, show] = useState<{
    key: string;
    offset: number;
    items: Row[];
    total: number;
  }>();
  const [failure, failed] = useState("");
  const bucket = taskView?.bucket,
    area = taskView?.area;
  const search = taskView ? q.trim() : "";
  const remote = !!taskView && (!!search || !!area || bucket !== "all");
  const key = JSON.stringify([
    t,
    state.revision,
    state.today,
    bucket,
    area,
    search,
  ]);
  const offset = cursor.key === key ? cursor.offset : 0;
  const pending = remote || offset > 0;
  const page =
    result?.key === key && result.offset === offset ? result : undefined;
  const requestKey = key + "." + offset;
  useEffect(() => {
    if (!pending) return;
    let active = true;
    const timer = setTimeout(
      () => {
        failed("");
        api("list", {
          table: t,
          offset,
          task_view: bucket ? { bucket, area, q: search } : undefined,
        })
          .then((v) => {
            if (active) show({ ...v, key, offset });
          })
          .catch((e) => {
            if (active) {
              failed(requestKey);
              notify(e?.code || "DATA");
            }
          });
      },
      search ? 150 : 0,
    );
    return () => {
      active = false;
      clearTimeout(timer);
    };
  }, [pending, key, t, offset, search, bucket, area, requestKey, notify]);
  const total = (pending ? page?.total : state.data[t]?.total) ?? 0;
  const next = (o: number) => changePage({ key, offset: o });
  const items: Row[] = (pending ? (page?.items ?? []) : rows(t)).filter(
    (x: Row) =>
      (!filter || filter(x)) &&
      (taskView || JSON.stringify(x).toLowerCase().includes(q.toLowerCase())),
  );
  const writable = !catalog[t].internal && !readonly;
  return (
    <section>
      <div className="line">
        <h2>{l(t)}</h2>
        <span className="badge">{pending && !page ? "—" : total}</span>
        {(rows(t).length > 5 || q.length > 0) && (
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
      {pending && !page && failure !== requestKey && (
        <p role="status">{tr("در حال خواندن…", "Loading…")}</p>
      )}
      {!items.length && (!pending || page) && (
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
      {(total || 0) > 100 && (
        <footer>
          {offset > 0 && (
            <button onClick={() => next(offset - 100)}>
              {tr("قبلی", "Previous")}
            </button>
          )}
          <bdi>
            {offset + 1} – {Math.min(offset + 100, total)}
          </bdi>
          {offset + 100 < total && (
            <button onClick={() => next(offset + 100)}>
              {tr("بعدی", "Next")}
            </button>
          )}
        </footer>
      )}
    </section>
  );
}
