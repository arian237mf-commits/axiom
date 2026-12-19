import type { RecordData as Row } from "./api";
function unit(name: string, row: Row) {
  if (name.endsWith("_ms")) return "ms";
  if (name.endsWith("_minutes")) return "min";
  if (name.endsWith("_seconds")) return "s";
  if (name.endsWith("_bp")) return "basis points";
  if (name === "size_bytes") return "bytes";
  if (name === "value" || name === "baseline" || name === "target")
    return row.unit ?? "";
  return "";
}
// Emit explicit presence and source identity, including for null and zero.
export function recordFields(data: Row) {
  const fields: Row[] = [];
  for (const [table, records] of Object.entries<Row[]>({
    ...data.records,
    plan_keys: data.plan_keys,
  })) {
    for (const row of records) {
      for (const [field, value] of Object.entries(row))
        fields.push({
          schema: data.schema,
          timezone: data.timezone,
          table,
          id: row.id ?? row.row_id,
          field,
          unit: unit(field, row),
          present: value != null,
          type: value == null ? "null" : typeof value,
          value: value ?? "",
        });
    }
  }
  return fields;
}
export function recordMarkdown(rows: Row[], fa: boolean) {
  const text = (v: unknown) =>
    String(v)
      .replaceAll("&", "&amp;")
      .replaceAll("<", "&lt;")
      .replaceAll(">", "&gt;")
      .replace(/[\\`*_{}[\]()!|#~]/g, "\\$&")
      .replace(/\r?\n/g, "<br>");
  return [
    "# AXIOM · " + (fa ? "خروجی رکوردها" : "Record export"),
    "",
    '<div dir="' + (fa ? "rtl" : "ltr") + '">',
    "",
    "| Table | ID | Field | Unit | Type | Value |",
    "|---|---|---|---|---|---|",
    ...rows.map(
      (r) =>
        "| " +
        [r.table, r.id, r.field, r.unit, r.type, r.present ? r.value : "—"]
          .map(text)
          .join(" | ") +
        " |",
    ),
    "",
    "</div>",
  ].join("\n");
}
