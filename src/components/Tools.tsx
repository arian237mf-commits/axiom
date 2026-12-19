import { useState, type ReactNode } from "react";
import { Records } from "./Records";
import { useApp, type Row, Modal } from "../app/context";
import { Upload, download } from "./Files";
import Papa from "papaparse";
export function Tabs({ tabs }: { tabs: Record<string, ReactNode> }) {
  const { l } = useApp(),
    [tab, select] = useState(Object.keys(tabs)[0]);
  return (
    <>
      <div className="line tabs">
        {Object.keys(tabs).map((k) => (
          <button
            key={k}
            onClick={() => select(k)}
            className={k === tab ? "chosen" : ""}
          >
            {l(k)}
          </button>
        ))}
      </div>
      {tabs[tab] ?? <Records t={tab} />}
    </>
  );
}
export function csv(rows: Row[]) {
  return (
    "\ufeff" +
    Papa.unparse(rows, { escapeFormulae: /^[\s\uFEFF]*[=+@-]|^[\t\r]/ })
  );
}
export function Export({ t, data }: { t: string; data: Row[] }) {
  const { tr } = useApp();
  return (
    <div className="line">
      <small>{tr("خروجی نمای فعلی", "Export current view")}</small>
      {["json", "csv", "md"].map((k) => (
        <button
          key={k}
          onClick={() =>
            download(
              t + "." + k,
              k === "csv"
                ? csv(data)
                : k === "md"
                  ? data
                      .map(
                        (r) =>
                          "## " +
                          (r.title || r.id) +
                          "\n\n" +
                          (r.body_md ||
                            Object.entries(r)
                              .filter((x) => x[1] != null)
                              .map(([f, v]) => "- " + f + " · " + v)
                              .join("\n")),
                      )
                      .join("\n\n")
                  : data,
            )
          }
        >
          {k.toUpperCase()} ↓
        </button>
      ))}
    </div>
  );
}
export function Import({
  accept,
  convert,
}: {
  accept: string;
  convert: (text: string) => Row[];
}) {
  const { run, tr, notify, state } = useApp(),
    [preview, show] = useState<Row[]>(),
    [report, reportOf] = useState<Row>(),
    [mapping, map] = useState<Record<string, string | null>>({});
  return (
    <>
      <Upload
        accept={accept}
        label={tr("وارد کردن با پیش‌نمایش", "Import with preview")}
        read={async (s) => {
          try {
            const parsed = convert(s);
            map({});
            reportOf(undefined);
            if (parsed.some((v) => v.table === "calendar_events")) {
              const result = await run(
                "calendar_preview",
                { entries: parsed },
                true,
              );
              if (!result) return;
              reportOf(result);
            }
            show(parsed);
          } catch (e) {
            notify(String(e));
          }
        }}
      />
      {preview && (
        <Modal title={tr("پیش‌نمایش", "Preview")} close={() => show(undefined)}>
          <p>{preview.length}</p>
          {report?.duplicates.length > 0 && (
            <p>
              {tr(
                "شناسه‌های تکراری وارد نمی‌شوند",
                "Duplicate UIDs will be skipped",
              )}{" "}
              · {report?.duplicates.join(", ")}
            </p>
          )}
          {report?.missing.map((m: Row, i: number) => (
            <label key={i}>
              {tr("پیوند پیدا نشد", "Missing link")} · {m.uid} · {m.field} ·{" "}
              {m.title || m.id}
              <select
                value={mapping[m.id] === null ? "-" : mapping[m.id] || ""}
                onChange={(e) =>
                  map({
                    ...mapping,
                    [m.id]: e.target.value === "-" ? null : e.target.value,
                  })
                }
              >
                <option value="" disabled>
                  {tr("انتخاب کنید", "Select a resolution")}
                </option>
                <option value="-">
                  {tr("بدون پیوند وارد شود", "Import without this link")}
                </option>
                {m.match && (
                  <option value={m.match}>
                    {tr("هم‌نام یکتا", "Unique title match")} · {m.match}
                  </option>
                )}
                {state.options[m.field === "area_id" ? "life_areas" : "tasks"]
                  ?.filter((v) => v.id !== m.match)
                  .map((v) => (
                    <option key={v.id} value={v.id}>
                      {v.title} · {v.id}
                    </option>
                  ))}
              </select>
            </label>
          ))}

          <pre>{JSON.stringify(preview.slice(0, 30), null, 2)}</pre>
          <button
            disabled={report?.missing.some(
              (m: Row) => !Object.hasOwn(mapping, m.id),
            )}
            onClick={async () => {
              if (await run("bulk", { entries: preview, link_map: mapping }))
                show(undefined);
            }}
          >
            {tr("تأیید ورود", "Confirm import")}
          </button>
        </Modal>
      )}
    </>
  );
}
