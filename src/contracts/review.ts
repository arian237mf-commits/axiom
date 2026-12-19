import type { RecordData } from "./api";

// Export ordinary text in a self-contained document. Never interpret journal or user HTML.
function reviewParts(entry: RecordData, fa: boolean) {
  const r = JSON.parse(entry.snapshot_json);
  const text = (v: unknown) =>
    String(v ?? "—")
      .replaceAll("&", "&amp;")
      .replaceAll("<", "&lt;")
      .replaceAll(">", "&gt;")
      .replaceAll('"', "&quot;")
      .replaceAll("'", "&#39;");
  const tr = (a: string, b: string) => (fa ? a : b);
  const heading = tr("گزارش بازبینی", "Review report");
  const fields = [
    [
      tr("دقیقه ثبت‌شده", "Logged minutes"),
      r.totals?.actual_seconds === null
        ? "—"
        : (r.distribution.seconds / 60).toFixed(1),
    ],
    [tr("خروجی‌ها", "Outputs"), r.outputs],
    [tr("مرور", "Reviews"), r.review_count],
    [
      tr("اختلاف توزیع", "Allocation drift"),
      r.distribution.status === "measured"
        ? (100 * r.distribution.drift).toFixed(1) + "%"
        : tr("داده کافی نیست", "Insufficient data"),
    ],
    [tr("نسخهٔ برنامه", "Plan version"), r.version],
    [tr("نسخهٔ بازبینی", "Review revision"), entry.version_no ?? 1],
    [tr("منطقهٔ زمانی", "Time zone"), r.timezone],
    [tr("دقایق برنامهٔ اول", "Accepted minutes"), r.totals?.baseline_minutes],
    [tr("دقایق بازنگری‌شده", "Adjusted minutes"), r.totals?.adjusted_minutes],
    [tr("روزهای بدون گزارش", "Unlogged days"), r.consistency?.unknown],
    [tr("موانع", "Obstacles"), entry.obstacles],
    [tr("یادداشت", "Notes"), entry.notes],
    [tr("تصمیم‌ها", "Decisions"), entry.decisions],
    [tr("اقدام بعدی", "Next action"), entry.next_action],
    [tr("تاریخ بعدی", "Next review"), entry.next_date],
  ];
  for (const [key, title] of [
    ["risks", tr("ریسک", "Risk")],
    ["deadlines", tr("موعد", "Deadline")],
    ["upcoming", tr("پیش رو", "Upcoming")],
    ["unresolved", tr("تعهد", "Commitment")],
    ["outstanding", tr("مرور باز", "Review due")],
  ]) {
    for (const item of r[key] ?? [])
      fields.push([
        title,
        [item.title, item.due_date, item.reasons?.join(", ")]
          .filter(Boolean)
          .join(" · "),
      ]);
  }
  const table = [
    tr("تاریخ", "Day"),
    tr("مبنای دقیقه", "Baseline min"),
    tr("اصلاح‌شده", "Adjusted min"),
    tr("عملکرد", "Actual min"),
    tr("خروجی‌ها", "Outputs"),
  ];
  return { fields, heading, table, r, text };
}
export function reviewMarkdown(entry: RecordData, fa: boolean) {
  const { fields, heading, table, r, text } = reviewParts(entry, fa);
  const safe = (v: unknown) =>
    text(v)
      .replace(/[\\`*_{}[\]()!|#>~]/g, "\\$&")
      .replace(/\r?\n/g, "<br>");
  const line = (cells: unknown[]) => "| " + cells.map(safe).join(" | ") + " |";
  const daily = r.series.map((d: RecordData) =>
    line([
      d.day,
      d.base,
      d.adjusted,
      d.seconds == null ? null : (d.seconds / 60).toFixed(1),
      d.outputs,
    ]),
  );
  const dir = fa ? "rtl" : "ltr";
  return [
    "# AXIOM · " + heading,
    "",
    '<div dir="' + dir + '">',
    "",
    safe(r.from) + " – " + safe(r.to),
    "",
    ...fields.map(([k, v]) => "- **" + safe(k) + "** · " + safe(v)),
    "",
    line(table),
    "| --- | --- | --- | --- | --- |",
    ...daily,
    "",
    "</div>",
  ].join("\n");
}
export function printableReview(entry: RecordData, fa: boolean) {
  const { fields, heading, table, r, text } = reviewParts(entry, fa);
  return (
    '<!doctype html><html lang="' +
    (fa ? "fa" : "en") +
    '" dir="' +
    (fa ? "rtl" : "ltr") +
    '"><head><meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="default-src \'none\'; style-src \'unsafe-inline\'"><title>AXIOM · ' +
    heading +
    "</title><style>body{font:11pt/1.8 Segoe UI,Tahoma,sans-serif;margin:auto;max-width:52rem;color:#142739;padding:2rem}h1,dt{color:#087568}dt{font-weight:700}dd{margin:0;white-space:pre-wrap;overflow-wrap:anywhere}table{border-collapse:collapse;width:100%;text-align:start}th,td{border:1px solid #b9c6cd;padding:.35rem;text-align:start}tr{break-inside:avoid}@media print{body{padding:0}}</style></head><body><h1>AXIOM · " +
    heading +
    "</h1><p><bdi>" +
    text(r.from) +
    " – " +
    text(r.to) +
    "</bdi></p><dl>" +
    fields
      .map(
        ([k, v]) =>
          "<dt>" + text(k) + '</dt><dd dir="auto">' + text(v) + "</dd>",
      )
      .join("") +
    "</dl><table><thead><tr>" +
    table.map((k) => "<th>" + k + "</th>").join("") +
    "</tr></thead><tbody>" +
    r.series
      .map(
        (d: RecordData) =>
          "<tr>" +
          [
            d.day,
            d.base,
            d.adjusted,
            d.seconds == null ? null : (d.seconds / 60).toFixed(1),
            d.outputs,
          ]
            .map((v) => "<td>" + text(v) + "</td>")
            .join("") +
          "</tr>",
      )
      .join("") +
    "</tbody></table></body></html>"
  );
}
