import { useEffect, useState } from "react";
import { useApp, type Row } from "../app/context";
import { api } from "../contracts/api";
import { download } from "../components/Files";
import { csv } from "../components/Tools";
import { recordFields, recordMarkdown } from "../contracts/portable";
import { desktop } from "../app/native";

export function BackupProgress({ onFinish }: { onFinish: () => void }) {
  const { tr, l, notify, busy } = useApp();
  const [progress, set] = useState<Row>();
  useEffect(() => {
    let active = true;
    let timer: number;
    async function refresh() {
      try {
        const current = await api("backup_status");
        if (!active) return;
        set(current ?? undefined);
        if (current) timer = window.setTimeout(refresh, 250);
        else if (progress) onFinish();
        else if (desktop || busy)
          timer = window.setTimeout(refresh, busy ? 300 : 3000);
      } catch {
        if (active) notify("ARCHIVE");
      }
    }
    void refresh();
    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, [busy, !!progress]);
  if (!progress) return null;
  return (
    <div role="status">
      {l(progress.phase)} ·{" "}
      {progress.total > 0 && (
        <bdi>
          {progress.done} / {progress.total}
        </bdi>
      )}
      <progress
        aria-label={l(progress.phase)}
        max={progress.total || 1}
        value={progress.total ? progress.done : undefined}
      />
      {progress.cancellable && (
        <button
          onClick={async () => {
            try {
              await api("cancel_backup", { id: progress.id });
            } catch {
              notify("STALE");
            }
          }}
        >
          {tr("لغو پشتیبان‌گیری", "Cancel backup")}
        </button>
      )}
    </div>
  );
}
export function Portable() {
  const { tr, fa, run, busy } = useApp();
  const [journal, include] = useState(false),
    [format, choose] = useState("json");
  return (
    <details>
      <summary>{tr("خروجی رکوردها", "Export records")}</summary>
      <p>
        {tr(
          "این خروجی شامل یادداشت‌ها، مسیر فایل‌ها و سوابق است. فایل‌های پیوست در آن نیستند. برای بازیابی از پشتیبان استفاده کنید.",
          "Includes notes, paths and history. No attachment bytes. Use a verified backup for restoration.",
        )}
      </p>
      <label>
        <input
          type="checkbox"
          checked={journal}
          onChange={(e) => include(e.target.checked)}
        />
        {tr("شامل دفتر خصوصی", "Include private journal")}
      </label>
      <select
        aria-label={tr("قالب", "Format")}
        value={format}
        onChange={(e) => choose(e.target.value)}
      >
        <option value="json">JSON</option>
        <option value="csv">CSV</option>
        <option value="md">Markdown</option>
      </select>
      <button
        disabled={busy}
        onClick={async () => {
          if (
            journal &&
            !confirm(
              tr(
                "دفتر خصوصی در فایل رمزگذاری‌نشده قرار می‌گیرد. ادامه؟",
                "Include private entries in an unencrypted file?",
              ),
            )
          )
            return;
          const source = await run(
            "portable_export",
            { journal, confirm: journal ? "EXPORT PRIVATE" : "EXPORT" },
            true,
          );
          if (!source) return;
          const fields =
            format === "json" ? [] : recordFields(JSON.parse(source));
          download(
            "axiom-records." + format,
            format === "json"
              ? source
              : format === "csv"
                ? csv(fields)
                : recordMarkdown(fields, fa),
          );
        }}
      >
        {tr("ذخیرهٔ خروجی", "Save export")}
      </button>
    </details>
  );
}
export function Storage({ data, reload }: { data: Row; reload: () => void }) {
  const { state, tr, run, l } = useApp();
  const [typed, set] = useState("");
  return (
    <section>
      <h2>{tr("ذخیره‌سازی محلی", "Local storage")}</h2>
      <bdi>{data.location}</bdi>
      <table>
        <caption>{tr("حجم فایل‌ها به بایت", "File sizes in bytes")}</caption>
        <tbody>
          {[
            "database",
            "auxiliary",
            "managed",
            "archives",
            "temporary",
            "other",
            "total",
          ].map((k) => (
            <tr key={k}>
              <th scope="row">{l(k)}</th>
              <td>{data[k].toLocaleString()}</td>
            </tr>
          ))}
        </tbody>
      </table>
      <p>
        {tr(
          "ارجاع به نسخه‌های داخلی / فایل‌های یکتا / پیوندهای بیرونی",
          "Managed references / distinct files / external links",
        )}{" "}
        · {data.managed_references} / {data.unique_managed} / {data.linked}
      </p>
      <p>
        {tr("پیوندهای ناموجود یا ناسازگار", "Missing or mismatched files")} ·{" "}
        {data.missing.length}
      </p>
      {data.missing.map((x: Row) => (
        <p key={x.id}>
          {x.original_name} · {x.managed ? l("managed") : l("linked")} ·{" "}
          {x.resource_id}
        </p>
      ))}
      <button onClick={reload}>
        {tr("به‌روزرسانی فهرست", "Refresh inventory")}
      </button>
      <button
        onClick={async () => {
          if (
            confirm(
              tr(
                "فقط نسخه‌های داخلی بدون ارجاع حذف شوند؟",
                "Remove detached, unreferenced managed copies?",
              ),
            ) &&
            (await run("collect_managed", { confirm: true }))
          )
            reload();
        }}
      >
        {tr("پاک‌سازی نسخه‌های بدون ارجاع", "Clean up detached copies")}
      </button>
      {!state.demo && data.demo_exists && (
        <details>
          <summary>{tr("حذف محیط نمونه", "Remove demo workspace")}</summary>
          <p>
            {tr(
              "کل پوشهٔ نمونه، شامل پشتیبان‌های محلی آن، حذف می‌شود. بنویسید",
              "This removes the demo and its local archives. Type",
            )}{" "}
            <bdi>DELETE DEMO</bdi>
          </p>
          <input
            aria-label="DELETE DEMO"
            value={typed}
            onChange={(e) => set(e.target.value)}
          />
          <button
            className="danger"
            disabled={typed !== "DELETE DEMO"}
            onClick={async () => {
              if (await run("remove_demo", { confirm: typed })) {
                set("");
                reload();
              }
            }}
          >
            {tr("تأیید حذف نمونه", "Delete demo permanently")}
          </button>
        </details>
      )}
    </section>
  );
}
