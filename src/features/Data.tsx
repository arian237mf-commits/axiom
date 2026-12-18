import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useApp, type Row, Modal } from "../app/context";
import { download } from "../components/Files";
import { api } from "../contracts/api";
import { desktop } from "../app/native";
import guide from "../../docs/USER_GUIDE_FA.md?raw";
import notices from "../../THIRD_PARTY_NOTICES.md?raw";
export function Data() {
  const { state, tr, l, run, notify, busy } = useApp(),
    [files, show] = useState<Row[]>([]),
    [preview, select] = useState<Row>(),
    [text, type] = useState(""),
    [audit, list] = useState<Row[]>([]),
    [trash, bin] = useState<Row[]>([]),
    [health, check] = useState<Row>();
  const [directory, displayDirectory] = useState("");
  function reload() {
    if (desktop)
      void invoke<Row>("archive_file", { action: "destination", name: "" })
        .then((v) => displayDirectory(v.path || ""))
        .catch(() => notify("ARCHIVE"));
    Promise.all([api("backups"), api("audit"), api("trash_list")])
      .then(([a, b, c]) => {
        show(a);
        list(b);
        bin(c);
      })
      .catch(() => notify("DATA"));
  }
  useEffect(reload, [state.revision]);
  const warning = tr(
    "پشتیبان کامل رمزگذاری نشده و شامل دفتر شخصی است. فایل‌های پیوندی فقط با مسیر ذخیره می‌شوند. یک نسخه روی دیسک دیگری نگه دارید.",
    "Full backups are unencrypted and include your journal. Linked files retain paths only. Keep a copy on another disk.",
  );
  async function picker(action: string, name = "") {
    try {
      const result = await invoke<Row>("archive_file", { action, name });
      if (result && (action === "mirror" || action === "unmirror"))
        displayDirectory(result.path || "");
      if (action === "import" && result) {
        select(result);
        reload();
      }
    } catch {
      notify("ARCHIVE");
    }
  }
  async function replace() {
    if (await run("replace", { name: preview?.name, confirm: text }))
      location.reload();
  }
  return (
    <>
      <section>
        <p>
          {tr("حجم پشتیبان‌های محلی", "Local archive size")} ·{" "}
          {(files.reduce((n, r) => n + r.bytes, 0) / 1048576).toFixed(2)} MiB
        </p>
        {desktop && (
          <>
            <p>
              {tr(
                "نسخهٔ دوم روزانه رمزگذاری نشده است. پاک‌سازی مقصد دستی است.",
                "Daily copies are unencrypted. Manage retention on the second disk manually.",
              )}
            </p>
            <button onClick={() => picker("mirror")}>
              {tr(
                "انتخاب پوشهٔ محلی برای نسخهٔ دوم",
                "Choose a second local backup folder",
              )}
            </button>
            {directory && (
              <>
                <bdi>{directory}</bdi>
                <button onClick={() => picker("unmirror")}>
                  {tr("قطع نسخهٔ دوم", "Stop secondary copies")}
                </button>
              </>
            )}
          </>
        )}
        <h2>{tr("پشتیبان و بازیابی", "Backups and restore")}</h2>
        <p className="danger">{warning}</p>
        <div className="line">
          <button
            className="primary"
            onClick={async () => {
              if (await run("backup", {}, true)) reload();
            }}
          >
            {tr("پشتیبان تازه", "Create backup")}
          </button>
          {desktop && (
            <button onClick={() => picker("import")}>
              {tr("بررسی فایل پشتیبان", "Inspect backup file")}
            </button>
          )}
          <button onClick={async () => check(await run("health", {}, true))}>
            {tr("بررسی سلامت", "Integrity check")}
          </button>
        </div>
        {health && (
          <p>
            SQLite · {health.integrity} · schema {health.schema} · #
            {health.revision}{" "}
            <button
              onClick={() =>
                download("diagnostics.json", { ...health, version: "1.0.0" })
              }
            >
              {tr("گزارش فنی", "Diagnostics")}
            </button>
          </p>
        )}
        {files.map((f) => (
          <article className="line" key={f.name}>
            <bdi>{f.name}</bdi> · {Math.ceil(f.bytes / 1024)} KB
            <button
              onClick={async () => {
                const v = await run("verify", { name: f.name }, true);
                if (v) select({ ...v, name: f.name });
              }}
            >
              {tr("بررسی و پیش‌نمایش", "Verify & preview")}
            </button>
            {desktop && (
              <button onClick={() => picker("export", f.name)}>ZIP ↓</button>
            )}
          </article>
        ))}
      </section>
      <section>
        <h2>
          {tr("زباله‌دان", "Trash")} · {trash.length}
        </h2>
        {trash.map((r) => (
          <article className="line" key={r.id}>
            {l(r.entity)} · {r.title}
            <button
              onClick={() => run("restore", { id: r.id, table: r.entity })}
            >
              {tr("بازگردانی", "Restore")}
            </button>
            <button
              className="danger"
              onClick={async () => {
                if (
                  await confirm(
                    tr(
                      "رکورد اصلی پس از پشتیبان‌گیری حذف می‌شود. تاریخچه و نسخه‌های پشتیبان باقی می‌مانند. ادامه؟",
                      "Permanently remove the original row after backup? Logs and backup copies remain.",
                    ),
                  )
                )
                  await run("purge", {
                    table: r.entity,
                    id: r.id,
                    confirm: "DELETE",
                  });
              }}
            >
              {tr("حذف دائمی", "Purge")}
            </button>
          </article>
        ))}
        <details>
          <summary>{tr("رویدادهای اخیر", "Recent audit events")}</summary>
          {audit.map((r, i) => (
            <p dir="ltr" key={i}>
              {new Date(r.at_ms).toISOString()} · {r.action} · {r.entity_type}
            </p>
          ))}
        </details>
      </section>
      <section>
        <p>
          AXIOM · 1.0.0 ·{" "}
          {tr(
            "پیش از انتشار · همگام‌سازی در نسخه آینده",
            "Pre-release · Sync planned for a future version",
          )}
        </p>
        <div className="line">
          <button
            onClick={async () => {
              if (await run("workspace", { demo: !state.demo }))
                location.reload();
            }}
          >
            {state.demo
              ? tr("بازگشت به محیط اصلی", "Return to production")
              : tr("ورود به محیط نمونه جدا", "Open isolated demo")}
          </button>
          <button className="danger" onClick={() => select({})}>
            {tr("بازنشانی محیط", "Reset workspace")}
          </button>
        </div>
      </section>
      <section>
        <details>
          <summary>راهنمای فارسی AXIOM</summary>
          <pre
            dir="rtl"
            lang="fa"
            style={{
              whiteSpace: "pre-wrap",
              overflowWrap: "anywhere",
              fontFamily: "inherit",
            }}
          >
            {guide}
          </pre>
        </details>
        <details>
          <summary>{tr("مجوزهای نرم‌افزار", "Third-party notices")}</summary>
          <pre
            dir="ltr"
            style={{ whiteSpace: "pre-wrap", overflowWrap: "anywhere" }}
          >
            {notices}
          </pre>
        </details>
      </section>
      {preview && (
        <Modal
          close={() => {
            select(undefined);
            type("");
          }}
          title={
            preview.name
              ? tr("پیش‌نمایش بازیابی", "Restore preview")
              : tr("بازنشانی", "Reset")
          }
        >
          <p>{warning}</p>
          {preview.name && (
            <p>
              {new Date(preview.created).toLocaleString()} · AXIOM {preview.app}{" "}
              · {l("tasks")} {preview.tasks} · {l("study_sessions")}{" "}
              {preview.sessions} · {preview.files} {l("file")}
            </p>
          )}
          <p>
            {tr(
              "همه داده‌های این محیط پس از تهیه پشتیبان جایگزین می‌شود. برای تأیید بنویسید",
              "This replaces this entire workspace after backup. Type",
            )}{" "}
            <bdi>{preview.name ? "RESTORE" : "RESET"}</bdi>
          </p>
          <input
            aria-label="Confirmation"
            value={text}
            onChange={(e) => type(e.target.value)}
          />
          <button
            className="danger"
            disabled={busy || text !== (preview.name ? "RESTORE" : "RESET")}
            onClick={replace}
          >
            {tr("تأیید جایگزینی", "Confirm replacement")}
          </button>
        </Modal>
      )}
    </>
  );
}
