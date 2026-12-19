import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Field, useApp, type Row } from "../app/context";
import { api } from "../contracts/api";
import { decodeCards, encodeCards } from "../contracts/cards";
import { download, Upload } from "../components/Files";

function useQuery(op: string, payload: Row, enabled = true) {
  const { state } = useApp();
  const key = JSON.stringify([op, payload, state.revision]);
  const [response, set] = useState<{
    key: string;
    data?: any;
    error?: string;
  }>();
  useEffect(() => {
    if (!enabled) return;
    let alive = true;
    const [command, params] = JSON.parse(key);
    const handle = setTimeout(
      () =>
        api(command, params)
          .then((data) => {
            if (alive) set({ key, data });
          })
          .catch((e) => {
            if (alive) set({ key, error: e?.code || "ERROR" });
          }),
      150,
    );
    return () => {
      alive = false;
      clearTimeout(handle);
    };
  }, [key, enabled]);
  return response?.key === key ? response : { key };
}

export function FileLinks({
  owner,
  id,
  url,
}: {
  owner: string;
  id: string;
  url?: string;
}) {
  const { tr, state, update, notify, run } = useApp();
  const [open, toggle] = useState(false),
    [version, refresh] = useState(0);
  const files = useQuery("owner_files", { owner, id, version }, open);
  async function file(action: string, item?: Row) {
    const target = item?.original_name || url || "";
    if (
      (action === "file" || action === "url") &&
      !confirm(tr("باز شود؟ ", "Open this location? ") + target)
    )
      return;
    try {
      await invoke("resource", {
        id: item?.id ?? id,
        owner,
        action,
        revision: state.revision,
      });
      update();
      refresh((x) => x + 1);
    } catch {
      notify("FILE");
    }
  }
  return (
    <details onToggle={(e) => toggle(e.currentTarget.open)}>
      <summary>{tr("فایل‌ها و پیوست‌ها", "Files and attachments")}</summary>
      <div className="line">
        {url && (
          <button onClick={() => file("url")}>
            {tr("باز کردن نشانی", "Open URL")}
          </button>
        )}
        <button onClick={() => file("copy")}>
          {tr("کپی در برنامه", "Managed copy")}
        </button>
        <button onClick={() => file("link")}>
          {tr("پیوند بدون پشتیبان", "Link without backup")}
        </button>
        {owner === "projects" && (
          <button onClick={() => file("folder")}>
            {tr("پیوند پوشه بدون پشتیبان", "Link folder without backup")}
          </button>
        )}
        <button onClick={() => refresh((x) => x + 1)}>
          {tr("بررسی دسترسی و صحت", "Check availability and integrity")}
        </button>
      </div>
      {files.error && <p role="alert">{files.error}</p>}
      {files.data?.map((x: Row) => (
        <div className="line" key={x.id}>
          <button disabled={!x.available} onClick={() => file("file", x)}>
            {x.original_name}
          </button>
          <span title={x.sha256}>
            {x.mime} · {x.size_bytes} B ·{" "}
            {x.managed
              ? tr("داخلی", "Managed")
              : tr("خارج از پشتیبان", "Excluded from backup")}
          </span>
          {!x.available && (
            <strong className="danger">
              {tr("گمشده یا مخدوش", "Missing or damaged")}
            </strong>
          )}
          <button
            onClick={() =>
              file(
                x.managed
                  ? "repair"
                  : x.mime === "inode/directory"
                    ? "refolder"
                    : "relink",
                x,
              )
            }
          >
            {x.managed
              ? tr("ترمیم با نسخهٔ یکسان", "Repair from identical copy")
              : tr("اتصال دوباره", "Relink")}
          </button>
          <button
            onClick={() =>
              confirm(
                tr(
                  "پیوست جدا شود؟ فایل بیرونی پاک نمی‌شود.",
                  "Detach this reference? External files are kept.",
                ),
              ) && run("detach", { id: x.id, confirm: true })
            }
          >
            {tr("جداسازی", "Detach")}
          </button>
        </div>
      ))}
    </details>
  );
}

export function History({ table, id }: { table: string; id: string }) {
  const { tr } = useApp();
  const [open, toggle] = useState(false);
  const entries = useQuery("history", { table, id }, open);
  return (
    <details onToggle={(e) => toggle(e.currentTarget.open)}>
      <summary>{tr("تاریخچه", "History")}</summary>
      {entries.error && <p role="alert">{entries.error}</p>}
      {entries.data?.map((e: Row) => (
        <details key={e.revision_after}>
          <summary>
            {new Date(e.at_ms).toLocaleString()} · {e.action} {e.reason}
          </summary>
          <pre dir="ltr">{e.diff_json}</pre>
        </details>
      ))}
    </details>
  );
}
export function SessionTools({ row }: { row: Row }) {
  const { tr, l, edit, run } = useApp();
  return (
    <>
      <p>
        {row.duration_seconds} s ·{" "}
        {row.continuation ? l(row.continuation) : "—"} · {row.outcome}
      </p>
      <div className="line">
        <button
          onClick={() =>
            edit("problem_records", {
              session_id: row.id,
              node_id: row.node_id,
              resource_id: row.resource_id,
              independent: 1,
            })
          }
        >
          {tr("ثبت تمرین مستقل", "Log independent exercise")}
        </button>
        <button
          onClick={async () => {
            const seconds = prompt(
              l("duration_seconds"),
              String(row.duration_seconds),
            );
            if (!seconds) return;
            const reason = prompt(l("reason"));
            if (reason?.trim())
              await run("correct_duration", {
                id: row.id,
                seconds: Number(seconds),
                reason,
              });
          }}
        >
          {tr("اصلاح مدت", "Correct duration")}
        </button>
        {row.node_id && (
          <button onClick={() => run("session_review", { id: row.id })}>
            {tr("ثبت یا حفظ مرور", "Schedule or retain review")}
          </button>
        )}
      </div>
      <FileLinks owner="study_sessions" id={row.id} />
      <History table="study_sessions" id={row.id} />
    </>
  );
}
function Score({ exam }: { exam: Row }) {
  const { tr } = useApp();
  return (
    <p>
      {exam.assessed_date} · {exam.title} · {exam.scope} · {exam.conditions} ·{" "}
      {exam.difficulty} · {exam.rubric} · {exam.scoring_system} · {exam.source}{" "}
      · {exam.result}{" "}
      {exam.cefr && (
        <strong>
          {tr("سطح ثبت‌شده در آزمون", "Reported assessment level")} {exam.cefr}
        </strong>
      )}{" "}
      {exam.fraction != null && (
        <>
          {exam.raw_score}/{exam.max_score} ·{" "}
          {exam.previous == null ? (
            tr("بدون آزمون پیشین هم‌سنخ", "No comparable prior result")
          ) : (
            <span title={exam.previous_id}>
              {tr("تغییر بر حسب واحد درصد", "Change in percentage points")}{" "}
              {((exam.fraction - exam.previous) * 100).toFixed(1)}
            </span>
          )}
        </>
      )}
    </p>
  );
}
function Range({
  from,
  to,
  set,
}: {
  from: string;
  to: string;
  set: (range: Row) => void;
}) {
  return (
    <div className="line">
      <Field
        kind="date"
        name="from"
        value={from}
        onChange={(v) => set({ from: v, to })}
      />
      <Field
        kind="date"
        name="to"
        value={to}
        onChange={(v) => set({ from, to: v })}
      />
    </div>
  );
}
function year(today: string) {
  return { from: today.slice(0, 4) + "-01-01", to: today };
}
export function Comparisons() {
  const { state, tr } = useApp();
  const [range, set] = useState<Row>(() => year(state.today));
  const results = useQuery(
    "assessment_history",
    range,
    !!range.from && !!range.to,
  );
  return (
    <details>
      <summary>
        {tr("مقایسهٔ آزمون‌های هم‌سنخ", "Comparable assessments")}
      </summary>
      <Range from={range.from} to={range.to} set={set} />
      <p>
        {tr(
          "فقط نوع، دامنه، شرایط، سطح سختی و معیار نمره‌دهی یکسان مقایسه می‌شوند.",
          "Comparisons require matching type, scope, conditions, difficulty, rubric and scale.",
        )}
      </p>
      {results.error && <p role="alert">{results.error}</p>}
      {results.data?.map((x: Row) => (
        <Score key={x.id} exam={x} />
      ))}
    </details>
  );
}
export function SkillReport() {
  const { state, tr, l, edit } = useApp();
  const [range, set] = useState<Row>(() => year(state.today));
  const { data, error } = useQuery(
    "skill_report",
    range,
    !!range.from && !!range.to,
  );
  const metrics = [
    "seconds",
    "reviews",
    "practice",
    "writing",
    "speaking",
    "vocabulary",
  ];
  return (
    <section>
      <h3>{tr("روند مهارت‌ها", "Skill trends")}</h3>
      <Range from={range.from} to={range.to} set={set} />
      <p>
        {tr(
          "مدرک CEFR از تعداد واژه یا زمان استنتاج نمی‌شود.",
          "Practice and time do not certify a CEFR level.",
        )}
      </p>
      {error && <p role="alert">{error}</p>}
      {data?.skills.map((skill: Row) => {
        const days: Row[] = data.series.filter(
          (r: Row) => r.skill === skill.id,
        );
        const cards: Row[] = data.cards.filter(
          (r: Row) => r.skill_id === skill.id,
        );
        const exams: Row[] = data.assessments.filter(
          (r: Row) => r.language_skill_id === skill.id,
        );
        return (
          <article key={skill.id}>
            <b>
              {skill.language} · {skill.title}
            </b>
            <p>
              {l("target")} · {skill.target || "—"} · {l("self_reported_level")}{" "}
              · {skill.self_reported_level || tr("نامعلوم", "Unknown")} ·{" "}
              {l("assessments")} {exams.length} ·{" "}
              {tr("کارت‌های افزوده", "Cards added")} {cards.length}
            </p>
            <p>
              {metrics
                .map(
                  (k) =>
                    l(k) +
                    " " +
                    (k === "seconds" && !days.some((x) => x.seconds != null)
                      ? "—"
                      : days.reduce((a, b) => a + (b[k] ?? 0), 0)),
                )
                .join(" · ")}
            </p>
            <details>
              <summary>
                {tr("روند روزانه و شواهد", "Daily trend and evidence")}
              </summary>
              <p>{skill.sample}</p>
              <table>
                <thead>
                  <tr>
                    <th>{l("local_date")}</th>
                    {metrics.map((k) => (
                      <th key={k}>{l(k)}</th>
                    ))}
                  </tr>
                </thead>
                <tbody>
                  {days.map((x) => (
                    <tr key={x.day}>
                      <td>{x.day}</td>
                      {metrics.map((k) => (
                        <td key={k}>{x[k] ?? "—"}</td>
                      ))}
                    </tr>
                  ))}
                </tbody>
              </table>
              {cards.map((x) => (
                <p key={x.id}>
                  <bdi>{x.front}</bdi> · <bdi>{x.back}</bdi> · {x.tags}
                </p>
              ))}
              {exams.map((x) => (
                <Score key={x.id} exam={x} />
              ))}
              {data.records
                .filter((r: Row) => r.skill_id === skill.id)
                .map((x: Row) => (
                  <p key={x.id}>
                    {x.local_date} · {l(x.kind)} · {x.title} · {x.outcome}
                  </p>
                ))}
            </details>
            <button
              onClick={() =>
                edit("assessments", { language_skill_id: skill.id })
              }
            >
              {tr("ثبت ارزیابی مهارت", "Record skill assessment")}
            </button>
            <button
              onClick={() =>
                edit("language_records", {
                  language_id: skill.language_id,
                  skill_id: skill.id,
                })
              }
            >
              {tr("ثبت تمرین", "Log practice")}
            </button>
          </article>
        );
      })}
    </section>
  );
}

export function CardTransfer() {
  const { run, tr, state } = useApp();
  const [batch, show] = useState<Row>(),
    [resolution, choose] = useState("keep"),
    [result, done] = useState<Row>();
  return (
    <section>
      <button
        onClick={async () => {
          const rows = await run("card_export", {}, true);
          if (rows) download("axiom-cards.csv", encodeCards(rows));
        }}
      >
        {tr("خروجی همه کارت‌ها", "Export all cards")} · CSV UTF-8
      </button>
      <Upload
        accept=".csv"
        label={tr("پیش‌نمایش کارت‌ها", "Preview cards")}
        read={async (text) => {
          show(undefined);
          done(undefined);
          choose("keep");
          const cards = decodeCards(text);
          const preview = await run("card_preview", { cards }, true);
          if (preview) show({ ...preview, cards, rev: state.revision });
        }}
      />
      {batch && (
        <>
          <p>
            {tr("تازه", "New")} {batch.inserted} ·{" "}
            {tr("ردیف‌های تکراری", "Duplicate rows")}{" "}
            {batch.duplicates.join(", ") || "—"}
          </p>
          <ol>
            {batch.cards.slice(0, 10).map((card: Row, i: number) => (
              <li key={i}>
                <bdi>{card.front}</bdi> · <bdi>{card.back}</bdi>
              </li>
            ))}
          </ol>
          {batch.duplicates.length > 0 && (
            <select
              aria-label={tr("حل تکرار", "Resolve duplicates")}
              value={resolution}
              onChange={(e) => choose(e.target.value)}
            >
              <option value="keep">
                {tr("نگهداری کارت موجود", "Keep existing cards")}
              </option>
              <option value="metadata">
                {tr(
                  "به‌روز کردن برچسب و پیوند و وضعیت",
                  "Update tags, links and status",
                )}
              </option>
            </select>
          )}
          <button
            disabled={batch.rev !== state.revision}
            onClick={async () => {
              const v = await run("card_import", {
                cards: batch.cards,
                resolution,
              });
              if (v) {
                done(v);
                show(undefined);
              }
            }}
          >
            {tr("تأیید ورود", "Confirm import")}
          </button>
        </>
      )}
      {result && (
        <p role="status">
          {tr("افزوده", "Inserted")} {result.inserted} ·{" "}
          {tr("ویرایش", "Updated")} {result.updated}
        </p>
      )}
    </section>
  );
}

export function Library() {
  const { tr, run, l, edit } = useApp();
  const [q, query] = useState(""),
    [kind, group] = useState(""),
    [offset, page] = useState(0),
    [removed, count] = useState<number>();
  const { data, error } = useQuery("library", { q, kind, offset });
  const name = (r: Row) =>
    [
      r.title,
      r.author,
      r.edition,
      r.translation,
      r.reference || r.reference_text,
    ]
      .filter(Boolean)
      .join(" · ");
  async function resolve(source: Row, target: Row, action: string) {
    const reason =
      action === "merge"
        ? prompt(
            tr(
              "انتقال پیوندها و بایگانی نسخه اول. دلیل ادغام؟",
              "Move links and archive the first record. Reason for merging?",
            ) +
              "\n" +
              name(source) +
              " → " +
              name(target),
          )
        : null;
    if (action === "merge" && !reason?.trim()) return;
    await run("resolve_resource", {
      action,
      source: source.id,
      target: target.id,
      reason,
      confirm: true,
    });
  }
  return (
    <section>
      <h3>{tr("مرور گروهی منابع", "Browse library")}</h3>
      <div className="line">
        <label>
          {l("kind")}
          <select
            value={kind}
            onChange={(e) => {
              group(e.target.value);
              page(0);
            }}
          >
            <option value="">{tr("همه", "All")}</option>
            {["book", "paper", "course", "link", "file", "video"].map((k) => (
              <option key={k} value={k}>
                {l(k)}
              </option>
            ))}
          </select>
        </label>
        <label>
          {tr(
            "عنوان، پدیدآور، برچسب یا شناسه",
            "Title, author, tag or identifier",
          )}
          <input
            value={q}
            onChange={(e) => {
              query(e.target.value);
              page(0);
            }}
          />
        </label>
      </div>
      {error && <p role="alert">{error}</p>}
      {data?.map((r: Row, i: number) => (
        <div key={r.id}>
          {data[i - 1]?.kind !== r.kind && <h4>{l(r.kind)}</h4>}
          <button onClick={() => edit("resources", r)}>{name(r)}</button> ·{" "}
          {r.doi || r.uri} · {r.sessions} {l("study_sessions")} · {r.links}{" "}
          {l("resource_links")}
          {(JSON.parse(r.suggestions) as Row[]).map((x) => (
            <div key={x.id} className="line">
              <span>
                {tr("شاید تکراری", "Possible duplicate")} · {name(x)}
              </span>
              <button onClick={() => resolve(x, r, "distinct")}>
                {tr("نسخه‌های متفاوت", "Keep separate")}
              </button>
              {!x.strategic && (
                <button onClick={() => resolve(x, r, "merge")}>
                  {tr("ادغام در منبع بالا", "Merge into first")}
                </button>
              )}
              {!r.strategic && (
                <button onClick={() => resolve(r, x, "merge")}>
                  {tr("نگه‌داشتن دومی", "Merge into second")}
                </button>
              )}
            </div>
          ))}
        </div>
      ))}
      <div className="line">
        {offset > 0 && (
          <button onClick={() => page(offset - 50)}>
            {tr("قبلی", "Previous")}
          </button>
        )}
        {data?.[0]?.total > offset + 50 && (
          <button onClick={() => page(offset + 50)}>
            {tr("بعدی", "Next")}
          </button>
        )}
        <button
          onClick={async () => {
            if (
              confirm(
                tr(
                  "نسخه‌های داخلی جداشده و بدون پیوند برای همیشه پاک شوند؟",
                  "Permanently remove detached managed copies with no remaining references?",
                ),
              )
            ) {
              const r = await run("collect_managed", { confirm: true });
              if (r) count(r.removed);
            }
          }}
        >
          {tr("پاکسازی فایل‌های بدون پیوند", "Clean up detached copies")}
        </button>
        {removed !== undefined && (
          <output>
            {tr("پاک شد", "Removed")} {removed}
          </output>
        )}
      </div>
    </section>
  );
}
