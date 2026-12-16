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
  const { run, tr, notify } = useApp(),
    [preview, show] = useState<Row[]>();
  return (
    <>
      <Upload
        accept={accept}
        label={tr("وارد کردن با پیش‌نمایش", "Import with preview")}
        read={(s) => {
          try {
            show(convert(s));
          } catch (e) {
            notify(String(e));
          }
        }}
      />
      {preview && (
        <Modal title={tr("پیش‌نمایش", "Preview")} close={() => show(undefined)}>
          <p>{preview.length}</p>
          <pre>{JSON.stringify(preview.slice(0, 30), null, 2)}</pre>
          <button
            onClick={async () => {
              if (await run("bulk", { entries: preview })) show(undefined);
            }}
          >
            {tr("تأیید ورود", "Confirm import")}
          </button>
        </Modal>
      )}
    </>
  );
}
