import { lazy, Suspense, useState } from "react";
import { useApp, type Row } from "../app/context";
import { Records } from "../components/Records";
import { Import, Tabs, Export } from "../components/Tools";
import { download } from "../components/Files";
import { fields } from "../contracts/api";
import {
  CardTransfer,
  Comparisons,
  FileLinks,
  History,
  Library,
  SessionTools,
  SkillReport,
} from "./Academic";
const GraphExchange = lazy(() => import("./GraphExchange"));
const Atlas = lazy(() => import("./Atlas"));
import Markdown from "./Markdown";
export { Markdown };
export function Reading({ t }: { t: string }) {
  const { rows } = useApp();
  return (
    <>
      <Records
        t={t}
        custom={(r) => (
          <>
            <Markdown text={r.body_md || ""} />
            <button onClick={() => download("axiom.md", r.body_md || "")}>
              Markdown ↓
            </button>
          </>
        )}
      />
      <Export t={t} data={rows(t)} />
    </>
  );
}
export function Knowledge() {
  const { state } = useApp();
  if (!state.atlas) return null;
  return (
    <Tabs
      tabs={{
        graph: (
          <>
            <Suspense fallback="…">
              <Atlas />
              <GraphExchange />
            </Suspense>
          </>
        ),
        knowledge_nodes: null,
        knowledge_edges: null,
        assessments: (
          <>
            <Comparisons />
            <Records
              t="assessments"
              custom={(r) => (
                <>
                  <FileLinks owner="assessments" id={r.id} />
                  <History table="assessments" id={r.id} />
                </>
              )}
            />
          </>
        ),
        mastery_evidence: null,
      }}
    />
  );
}
export function Queue() {
  const { state, run, tr, l } = useApp(),
    [shown, show] = useState(false),
    [reverse, flip] = useState(false);
  const q = state.queue || [],
    item = q[0];
  return (
    <>
      <section>
        <h2>
          {l("review_items")} · {q.length} / {state.review_due}
        </h2>
        {item ? (
          <>
            <h3 dir="auto">{reverse ? item.answer : item.question}</h3>
            <button onClick={() => flip(!reverse)}>
              ⇄ {tr("جهت کارت", "Reverse")}
            </button>
            {shown ? (
              <>
                <Markdown
                  text={String((reverse ? item.question : item.answer) || "—")}
                />
                <div className="line">
                  {["again", "hard", "good", "easy"].map((outcome) => (
                    <button
                      key={outcome}
                      onClick={async () => {
                        if (await run("grade", { id: item.id, outcome }))
                          show(false);
                      }}
                    >
                      {l(outcome)}
                    </button>
                  ))}
                </div>
              </>
            ) : (
              <button className="primary" onClick={() => show(true)}>
                {tr("نمایش پاسخ", "Reveal")}
              </button>
            )}
          </>
        ) : (
          <p>
            {state.review_due > 0
              ? tr(
                  "سقف مرور امروز پر شده است.",
                  "Daily limit reached. Remaining items stay due.",
                )
              : tr("مرور سررسیده ندارید", "No reviews due")}
          </p>
        )}
      </section>
      <Records t="review_items" />
    </>
  );
}
function Coverage() {
  const { state, tr } = useApp();
  const a = state.atlas;
  return (
    <section>
      <h2>{tr("پوشش موقت فصل‌ها", "Provisional chapter coverage")}</h2>
      <p>
        {tr(
          "مطالعه با خروجی · ارزیابی معتبر · سطح ۳ به بالا",
          "Study with output · verified assessment · level 3 or above",
        )}
      </p>
      {a?.imbalance?.map((w: Row) => (
        <article key={w.course}>
          {w.course} · {w.chapter} · {w.sessions} {tr("جلسه", "sessions")} ·{" "}
          {tr("میانگین سطح ارزیابی", "Mean assessed level")}{" "}
          {w.depth?.toFixed(1) ?? "—"}
          <p>
            {tr("فصل‌های بعدی بدون شاهد", "Later chapters without evidence")} ·{" "}
            {w.neglected.join(" · ")}
          </p>
        </article>
      ))}
      {a?.warnings?.map((w: Row) => (
        <article key={w.course}>
          {w.course} · {w.exam.title} · {w.exam.start_date} · {w.open}/{w.total}{" "}
          {tr(
            "بدون خروجی مطالعه، مرور کلی پیشنهاد می‌شود",
            "without study output. Consider a survey of the syllabus.",
          )}
        </article>
      ))}
      {Object.entries<number[]>(a?.courses || {}).map(
        ([k, [all, studied, verified, passed]]) => (
          <article key={k}>
            {k} · {studied}/{all} · {verified}/{all} · {passed}/{all}
            <progress max={all} value={studied} />
          </article>
        ),
      )}
      <small>
        {tr(
          "تمرین یکتا · مستقل · با کمک",
          "Distinct exercises · independent · assisted",
        )}{" "}
        · {a?.exercises?.unique_count ?? "—"} ·{" "}
        {a?.exercises?.independent ?? "—"} · {a?.exercises?.assisted ?? "—"} ·{" "}
        {tr("نامشخص", "Unclassified")} {a?.exercises?.unclassified ?? "—"}
      </small>
    </section>
  );
}
function Correction({ exam }: { exam: Row }) {
  const { tr, run } = useApp();
  const [title, set] = useState(""),
    [minutes, duration] = useState(15),
    [created, show] = useState("");
  return (
    <details>
      <summary>
        {tr("تمرین اصلاحی و مرور", "Corrective exercise and review")}
      </summary>
      {created ? (
        <p role="status">
          {tr("کار ثبت شد", "Task created")} · {created}
        </p>
      ) : (
        <>
          <p>
            {exam.result} · {exam.rubric}
          </p>
          <label>
            {tr("گام اصلاحی", "Corrective step")}
            <input value={title} onChange={(e) => set(e.target.value)} />
          </label>
          <label>
            {tr("دقیقه", "Minutes")}
            <input
              type="number"
              min={1}
              max={1440}
              value={minutes}
              onChange={(e) => duration(+e.target.value)}
            />
          </label>
          <button
            disabled={
              !title.trim() ||
              !Number.isInteger(minutes) ||
              minutes < 1 ||
              minutes > 1440
            }
            onClick={async () => {
              const id = await run("corrective_review", {
                id: exam.id,
                title,
                minutes,
              });
              if (id) show(id);
            }}
          >
            {tr(
              "ایجاد کار و حفظ یا افزودن مرور",
              "Create task and keep or schedule review",
            )}
          </button>
        </>
      )}
    </details>
  );
}
export function Study() {
  const { edit, tr } = useApp();
  return (
    <Tabs
      tabs={{
        study_sessions: (
          <>
            <Coverage />
            <Records
              t="study_sessions"
              custom={(row) => <SessionTools row={row} />}
            />
          </>
        ),
        problem_records: (
          <Records
            t="problem_records"
            custom={(r) => (
              <>
                <button
                  onClick={() =>
                    edit("problem_records", {
                      title: r.title,
                      node_id: r.node_id,
                      reference_text: r.reference_text,
                      resource_id: r.resource_id,
                      status: "retry",
                      unique_problem_key: r.unique_problem_key || r.id,
                    })
                  }
                >
                  {tr("تلاش تازه", "New attempt")}
                </button>
                <button
                  onClick={() => edit("review_items", { problem_id: r.id })}
                >
                  {tr("زمان‌بندی مرور", "Schedule review")}
                </button>
              </>
            )}
          />
        ),
        assessments: (
          <>
            <Comparisons />
            <Records
              t="assessments"
              custom={(r) => (
                <>
                  <FileLinks owner="assessments" id={r.id} />
                  <History table="assessments" id={r.id} />
                  {r.node_id && (
                    <>
                      {" "}
                      {r.result !== "pass" && <Correction exam={r} />}
                      <button
                        onClick={() =>
                          edit("mastery_evidence", {
                            assessment_id: r.id,
                            node_id: r.node_id,
                            evidence_kind: "assessment",
                          })
                        }
                      >
                        {tr("ثبت شاهد", "Add evidence")}
                      </button>
                    </>
                  )}
                </>
              )}
            />
          </>
        ),
        mastery_evidence: null,
        review_items: <Queue />,
        notes: <Reading t="notes" />,
      }}
    />
  );
}
export function Languages() {
  const { state, tr, rows, run } = useApp();
  const [card, showCard] = useState("");
  const languages = [
    [
      "en",
      "English",
      "Reading|Listening|Speaking|Writing|Scientific reading|Vocabulary",
    ],
    ["ar", "العربية", "صرف|نحو|جذر|فهم النص|قرآني وكلاسيكي|فصحى|استماع|محادثة"],
  ];
  const seeds = languages
    .filter(([code]) => !rows("languages").some((r) => r.code === code))
    .flatMap(([code, title, skills]) => [
      { table: "languages", key: "$" + code, data: { title, code, active: 1 } },
      ...skills.split("|").map((t) => ({
        table: "language_skills",
        data: { title: t, language_id: "$" + code },
      })),
    ]);
  return (
    <Tabs
      tabs={{
        languages: (
          <>
            {seeds.length > 0 && (
              <section>
                <button onClick={() => run("bulk", { entries: seeds })}>
                  {tr(
                    "افزودن الگوی انگلیسی و عربی",
                    "Add English and Arabic template",
                  )}
                </button>
              </section>
            )}
            {state.tracks?.map((x: Row) => (
              <article key={x.id}>
                <b>
                  {x.title} ·{" "}
                  {x.active === 0
                    ? tr("معوق", "Deferred")
                    : tr("فعال", "Active")}
                </b>
                <p>
                  {tr("تمرین", "Practice")} {x.practice} ·{" "}
                  {tr("مرور", "Reviews")} {x.reviews} ·{" "}
                  {tr("ارزیابی", "Assessments")} {x.assessed || "—"} ·{" "}
                  {tr("دقیقه", "Minutes")}{" "}
                  {x.seconds ? Math.floor(x.seconds / 60) : "—"}
                </p>
              </article>
            ))}
            <Records t="languages" />
            <Records
              t="language_skills"
              custom={(r) => (
                <>
                  <FileLinks owner="language_skills" id={r.id} />
                  <History table="language_skills" id={r.id} />
                </>
              )}
            />
            <SkillReport />
            {state.skills?.map((x: Row) => (
              <div key={x.id}>
                <b>
                  {x.language} · {x.title}
                </b>
                <p>
                  {tr("هدف", "Objective")} · {x.target || "—"} ·{" "}
                  {tr("تمرین", "Practice")} {x.practice} ·{" "}
                  {tr("ارزیابی", "Assessments")} {x.assessments} ·{" "}
                  {x.latest || "—"}
                </p>
              </div>
            ))}
          </>
        ),
        language_records: (
          <Records
            t="language_records"
            custom={(r) => (
              <>
                <FileLinks owner="language_records" id={r.id} />
                <History table="language_records" id={r.id} />
              </>
            )}
          />
        ),
        flashcards: (
          <>
            <Records
              t="flashcards"
              custom={(r) => (
                <button
                  disabled={!r.active && r.active !== null}
                  onClick={async () => {
                    const count = await run("bulk", {
                      entries: [
                        {
                          table: "flashcards",
                          data: {
                            front: r.back,
                            back: r.front,
                            tags: r.tags,
                            skill_id: r.skill_id,
                            language_id: r.language_id,
                            resource_id: r.resource_id,
                            active: 1,
                          },
                        },
                      ],
                    });
                    if (count !== undefined)
                      showCard(
                        count.count
                          ? tr("کارت معکوس ثبت شد", "Reverse card scheduled")
                          : tr("کارت موجود است", "Already present"),
                      );
                  }}
                >
                  {tr("مرور در جهت معکوس", "Schedule reverse card")}
                </button>
              )}
            />
            <p role="status">{card}</p>
            <CardTransfer />
          </>
        ),
        review_items: <Queue />,
        assessments: (
          <>
            <Comparisons />
            <Records
              t="assessments"
              custom={(r) => (
                <>
                  <FileLinks owner="assessments" id={r.id} />
                  <History table="assessments" id={r.id} />
                </>
              )}
            />
          </>
        ),
      }}
    />
  );
}
export function Resources() {
  const { rows } = useApp();
  return (
    <Tabs
      tabs={{
        resources: (
          <>
            <Library />
            <Records
              t="resources"
              custom={(r) => (
                <>
                  <p>
                    {r.author} · {r.bookmark} · {r.edition} · {r.translation}
                  </p>
                  <FileLinks owner="resources" id={r.id} url={r.uri} />
                  <History table="resources" id={r.id} />
                </>
              )}
            />
            <section>
              <Export
                t="resources"
                data={rows("resources").map((x) => fields("resources", x))}
              />
              <Import
                accept=".json"
                convert={(t) =>
                  JSON.parse(t).map((data: Row) => ({
                    table: "resources",
                    data,
                  }))
                }
              />
            </section>
          </>
        ),
        resource_links: null,
      }}
    />
  );
}
