import { lazy, Suspense, useState } from "react";
import { useApp, type Row } from "../app/context";
import { Records } from "../components/Records";
import { Import, Tabs, Export } from "../components/Tools";
import { download } from "../components/Files";
import { catalog } from "../contracts/api";
import { invoke } from "@tauri-apps/api/core";
import Papa from "papaparse";
import { marked } from "marked";
import DOMPurify from "dompurify";
import katex from "katex";
import "katex/dist/katex.min.css";
const Atlas = lazy(() => import("./Atlas"));
export function Markdown({ text }: { text: string }) {
  const parts = text.split(/(\$\$[\s\S]+?\$\$|\$[^$\n]+?\$)/g);
  return (
    <div className="markdown">
      {parts.map((s, i) => {
        if (i % 2 === 0) {
          const html = marked.parse(s, { async: false });
          return (
            <span
              key={i}
              dangerouslySetInnerHTML={{
                __html: DOMPurify.sanitize(html, {
                  ALLOWED_TAGS: [
                    "p",
                    "em",
                    "strong",
                    "ol",
                    "ul",
                    "li",
                    "pre",
                    "code",
                    "blockquote",
                    "br",
                    "h1",
                    "h2",
                    "h3",
                    "hr",
                    "table",
                    "thead",
                    "tbody",
                    "tr",
                    "td",
                    "th",
                  ],
                  ALLOWED_ATTR: [],
                }),
              }}
            />
          );
        }
        const d = s.startsWith("$$");
        const math = katex.renderToString(s.slice(d ? 2 : 1, d ? -2 : -1), {
          trust: false,
          throwOnError: false,
          displayMode: d,
          maxExpand: 500,
          maxSize: 20,
        });
        return (
          <bdi dir="ltr" key={i} dangerouslySetInnerHTML={{ __html: math }} />
        );
      })}
    </div>
  );
}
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
function fields(t: string, r: Row) {
  return Object.fromEntries(
    Object.keys(catalog[t].fields)
      .filter((k) => !catalog[t].fields[k].kind.startsWith("@"))
      .map((k) => [k, r[k]]),
  );
}
export function Knowledge() {
  const { state, tr } = useApp();
  const a = state.atlas;
  if (!a) return null;
  const graph = {
    schema_version: 1,
    kind: "axiom.graph",
    nodes: a.nodes.map((x: Row) => ({
      key: x.id,
      ...fields("knowledge_nodes", x),
    })),
    edges: a.edges.map((e: Row) => ({
      from: e.from_node_id,
      to: e.to_node_id,
      ...fields("knowledge_edges", e),
    })),
  };
  return (
    <Tabs
      tabs={{
        graph: (
          <>
            <Suspense fallback="…">
              <Atlas />
            </Suspense>
            <section>
              <button onClick={() => download("graph.json", graph)}>
                JSON ↓
              </button>
              <Import
                accept=".json"
                convert={(s) => {
                  const g = JSON.parse(s);
                  if (
                    g.schema_version !== 1 ||
                    g.kind !== "axiom.graph" ||
                    new Set(g.nodes.map((x: Row) => x.key)).size !==
                      g.nodes.length
                  )
                    throw Error("SCHEMA");
                  return [
                    ...g.nodes.map((x: Row) => ({
                      table: "knowledge_nodes",
                      key: "$" + x.key,
                      data: fields("knowledge_nodes", x),
                    })),
                    ...g.edges.map((e: Row) => ({
                      table: "knowledge_edges",
                      data: {
                        ...fields("knowledge_edges", e),
                        from_node_id: "$" + e.from,
                        to_node_id: "$" + e.to,
                      },
                    })),
                  ];
                }}
              />
              <small>
                {tr(
                  "تبادل ساختار نمودار بدون شواهد و پیوندهای بیرونی",
                  "Structural graph only. Evidence and external links excluded.",
                )}
              </small>
            </section>
          </>
        ),
        knowledge_nodes: null,
        knowledge_edges: null,
        assessments: null,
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
  const { state, tr, rows } = useApp();
  const a = state.atlas,
    problems = rows("problem_records");
  return (
    <section>
      <h2>{tr("پوشش موقت فصل‌ها", "Provisional chapter coverage")}</h2>
      <p>
        {tr(
          "مطالعه با خروجی · ارزیابی معتبر · سطح ۳ به بالا",
          "Study with output · verified assessment · level 3 or above",
        )}
      </p>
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
        · {new Set(problems.map((r) => r.unique_problem_key || r.id)).size} ·{" "}
        {problems.filter((r) => r.independent).length} ·{" "}
        {problems.filter((r) => r.independent === 0).length}
      </small>
    </section>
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
            <Records t="study_sessions" />
          </>
        ),
        problem_records: (
          <Records
            t="problem_records"
            custom={(r) => (
              <button
                onClick={() => edit("review_items", { problem_id: r.id })}
              >
                {tr("زمان‌بندی مرور", "Schedule review")}
              </button>
            )}
          />
        ),
        assessments: (
          <Records
            t="assessments"
            custom={(r) =>
              r.node_id && (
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
              )
            }
          />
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
            <Records t="language_skills" />
          </>
        ),
        language_records: <Records t="language_records" />,
        flashcards: (
          <>
            <Records t="flashcards" />
            <section>
              <Import
                accept=".csv"
                convert={(text) => {
                  const result = Papa.parse<Row>(text, {
                    header: true,
                    skipEmptyLines: true,
                  });
                  if (result.errors.length) throw Error("CSV");
                  return result.data.map((x) => ({
                    table: "flashcards",
                    data: {
                      front: x.front,
                      back: x.back,
                      tags: x.tags || null,
                      active: 1,
                    },
                  }));
                }}
              />
              <Export
                t="cards"
                data={rows("flashcards").map(({ front, back, tags }) => ({
                  front,
                  back,
                  tags,
                }))}
              />
            </section>
          </>
        ),
        review_items: <Queue />,
        assessments: null,
      }}
    />
  );
}
export function Resources() {
  const { state, update, tr, notify, rows, run } = useApp();
  async function file(id: string, action: string) {
    if (
      !(await confirm(
        tr(
          "عملیات فایل یا باز کردن پیوند تأیید شود؟",
          "Confirm file action or open link?",
        ),
      ))
    )
      return;
    try {
      await invoke("resource", { id, action, revision: state.revision });
      update();
    } catch {
      notify("FILE");
    }
  }
  return (
    <Tabs
      tabs={{
        resources: (
          <>
            <Records
              t="resources"
              custom={(r) => (
                <>
                  <p>
                    {r.author} · {r.bookmark}
                  </p>
                  <div className="line">
                    {r.uri && (
                      <button onClick={() => file(r.id, "url")}>
                        {tr("باز کردن نشانی", "Open URL")}
                      </button>
                    )}
                    <button onClick={() => file(r.id, "copy")}>
                      {tr("کپی در برنامه", "Managed copy")}
                    </button>
                    <button onClick={() => file(r.id, "link")}>
                      {tr("پیوند بدون پشتیبان", "Link without backup")}
                    </button>
                  </div>
                  {state.files
                    ?.filter((x: Row) => x.resource_id === r.id)
                    .map((x: Row) => (
                      <div className="line" key={x.id}>
                        <button onClick={() => file(x.id, "file")}>
                          {x.original_name} · {x.size_bytes} B
                        </button>
                        {x.managed === 0 && (
                          <button onClick={() => file(x.id, "relink")}>
                            {tr(
                              "تغییر مسیر فایل پیوندی",
                              "Relink external file",
                            )}
                          </button>
                        )}
                        <button
                          onClick={async () => {
                            if (
                              await confirm(
                                tr(
                                  "پیوست از فهرست خارج شود؟ اصل فایل و نسخه‌های پشتیبان باقی می‌مانند.",
                                  "Detach from the list? Original files and backup copies are retained.",
                                ),
                              )
                            )
                              await run("detach", { id: x.id, confirm: true });
                          }}
                        >
                          {tr("جداسازی", "Detach")}
                        </button>
                      </div>
                    ))}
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
