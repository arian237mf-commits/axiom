import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useApp, type Row, Modal } from "../app/context";
import { download } from "../components/Files";
import { api } from "../contracts/api";
import { Storage, Portable, BackupProgress } from "./Storage";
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
  const [target, destination] = useState<Row>({}),
    [inventory, store] = useState<Row>(),
    [links, inspect] = useState<Row>({}),
    [licenses, setLicenses] = useState(""),
    [diagnostics, diagnose] = useState<Row>();
  const directory = target.path;
  const [auditOffset, eventPage] = useState(0),
    [trashOffset, trashPage] = useState(0);

  function reload() {
    if (desktop)
      void invoke<Row>("archive_file", { action: "destination", name: "" })
        .then((v) => destination(v))
        .catch(() => notify("ARCHIVE"));
    Promise.all([
      api("backups"),
      api("audit", { offset: auditOffset }),
      api("trash_list", { offset: trashOffset }),
      api("storage"),
      api("diagnostics"),
    ])
      .then(([a, b, c, d, version]) => {
        store(d);
        diagnose(version);
        inspect({});
        show(a);
        list(b);
        bin(c);
      })
      .catch(() => notify("DATA"));
  }
  useEffect(reload, [state.revision, auditOffset, trashOffset]);
  const warning = tr(
    "پشتیبان کامل رمزگذاری نشده و شامل دفتر شخصی است. فایل‌های پیوندی فقط با مسیر ذخیره می‌شوند. یک نسخه روی دیسک دیگری نگه دارید.",
    "Full backups are unencrypted and include your journal. Linked files retain paths only. Keep a copy on another disk.",
  );
  async function picker(action: string, name = "") {
    try {
      const result = await invoke<Row>("archive_file", { action, name });
      if (result && (action === "mirror" || action === "unmirror"))
        destination(result);
      if (action === "import" && result) {
        select(result);
        reload();
      }
    } catch {
      notify("ARCHIVE");
    }
  }
  async function replace() {
    if (
      await run("replace", {
        name: preview?.name,
        confirm: text,
        archive_sha256: preview?.archive_sha256,
      })
    )
      location.reload();
  }
  return (
    <>
      {inventory && <Storage data={inventory} reload={reload} />}
      <section>
        <Portable />
        <BackupProgress onFinish={reload} />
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
                {!target.online && (
                  <p role="alert">
                    {tr(
                      "مقصد دوم در دسترس نیست. پشتیبان محلی حفظ می‌شود.",
                      "Secondary drive unavailable. Primary backup is retained.",
                    )}
                  </p>
                )}
                {target.same_volume === true && (
                  <p role="alert">
                    {tr(
                      "پوشهٔ دوم روی همان درایو است.",
                      "The second folder is on the same volume.",
                    )}
                  </p>
                )}
                <p>
                  {tr("در انتظار کپی", "Pending copies")} · {target.pending}
                </p>
                {target.last_daily && (
                  <button
                    onClick={async () => {
                      if (await run("retry_mirror", {}, true)) reload();
                    }}
                  >
                    {tr("تلاش دوباره برای کپی", "Retry secondary copy")}
                  </button>
                )}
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
                diagnostics && download("diagnostics.json", diagnostics)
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
              onClick={async () => {
                const v = await run(
                  "dependencies",
                  { table: r.entity, id: r.id },
                  true,
                );
                if (v) inspect({ ...links, [r.id]: v });
              }}
            >
              {tr("بررسی وابستگی‌ها", "Inspect dependencies")}
            </button>
            {links[r.id] && (
              <div>
                {links[r.id].locked && (
                  <p>
                    {tr(
                      "رکورد راهبردی قفل است.",
                      "Strategic record is locked.",
                    )}
                  </p>
                )}
                <p>
                  {tr("تعداد ارجاع‌ها", "References")} ·{" "}
                  {links[r.id].references.length}
                </p>
                {links[r.id].references.map((x: Row) => (
                  <p key={x.id + x.field}>
                    {l(x.table)} · {l(x.field)} · {x.id}{" "}
                    {x.trashed && l("trash")}
                  </p>
                ))}
                {links[r.id].references.some((x: Row) => x.detachable) && (
                  <p>
                    {tr(
                      "حذف دائمی، پیوند پیوست‌ها را نیز قطع می‌کند. فایل بیرونی حذف نمی‌شود.",
                      "Purging also removes attachment references. External files stay on disk.",
                    )}
                  </p>
                )}
              </div>
            )}
            <button
              onClick={() => run("restore", { id: r.id, table: r.entity })}
            >
              {tr("بازگردانی", "Restore")}
            </button>
            <button
              className="danger"
              disabled={!links[r.id]?.eligible}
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
                    detach_files: links[r.id]?.references.length > 0,
                  });
              }}
            >
              {tr("حذف دائمی", "Purge")}
            </button>
          </article>
        ))}
        {(trashOffset > 0 || trash.length === 100) && (
          <div>
            <button
              disabled={!trashOffset}
              onClick={() => trashPage(trashOffset - 100)}
            >
              {tr("قبلی", "Previous")}
            </button>
            <button
              disabled={trash.length < 100}
              onClick={() => trashPage(trashOffset + 100)}
            >
              {tr("بعدی", "Next")}
            </button>
          </div>
        )}
        <details>
          <summary>{tr("رویدادهای اخیر", "Recent audit events")}</summary>
          {(auditOffset > 0 || audit.length === 100) && (
            <div>
              <button
                disabled={!auditOffset}
                onClick={() => eventPage(auditOffset - 100)}
              >
                {tr("جدیدتر", "Newer")}
              </button>
              <button
                disabled={audit.length < 100}
                onClick={() => eventPage(auditOffset + 100)}
              >
                {tr("قدیمی‌تر", "Older")}
              </button>
            </div>
          )}
          {audit.map((r, i) => (
            <p dir="ltr" key={i}>
              {new Date(r.at_ms).toISOString()} · {r.action} · {r.entity_type}
            </p>
          ))}
        </details>
      </section>
      <section>
        <p>
          AXIOM · {diagnostics?.app} · SQLite {diagnostics?.sqlite} · schema{" "}
          {diagnostics?.schema} ·{" "}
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
          <button
            onClick={async () => {
              try {
                setLicenses((await import("../../LICENSES.txt?raw")).default);
              } catch {
                notify("DATA");
              }
            }}
          >
            {tr("متن کامل مجوزها", "Full license texts")}
          </button>
          {licenses && (
            <pre
              dir="ltr"
              style={{ whiteSpace: "pre-wrap", overflowWrap: "anywhere" }}
            >
              {licenses}
            </pre>
          )}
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
              <br /> schema {preview.source_schema} → {preview.schema} ·{" "}
              {preview.workspace ?? tr("نسخه قدیمی", "Legacy")} ·{" "}
              {preview.timezone}
              <br />
              {preview.dates?.first ?? "—"} – {preview.dates?.last ?? "—"} ·{" "}
              {tr("پیوندهای بیرونی", "External references")} {preview.linked}
              {preview.name && preview.workspace == null && (
                <p role="alert">
                  {tr(
                    "نسخهٔ قدیمی نوع محیط را ثبت نکرده است. پیش از بازیابی، مبدأ را بررسی کنید.",
                    "Legacy archive without a workspace label. Check its origin before restoring.",
                  )}
                </p>
              )}
              {preview.legacy_receipts > 0 && (
                <strong>
                  {tr(
                    " رسیدهای قدیمی بدون شناسهٔ محتوای تأییدشده",
                    " Legacy receipts without payload digests",
                  )}{" "}
                  · {preview.legacy_receipts}
                </strong>
              )}
              <br />
              {Object.entries(preview.counts ?? {}).map(([k, v]) => (
                <span key={k}>
                  {l(k)} {String(v)} ·{" "}
                </span>
              ))}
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
            disabled={
              busy ||
              (preview.workspace != null &&
                preview.workspace !== (state.demo ? "demo" : "production")) ||
              text !== (preview.name ? "RESTORE" : "RESET")
            }
            onClick={replace}
          >
            {tr("تأیید جایگزینی", "Confirm replacement")}
          </button>
        </Modal>
      )}
    </>
  );
}
