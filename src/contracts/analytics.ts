import type { RecordData as Row } from "./api";
export function unit(key: string) {
  if (/(_bp|target_bp)$/.test(key)) return "basis points";
  if (/seconds$/.test(key)) return "s";
  if (/(_minutes|^base|^adjusted|^estimate|^cumulative)$/.test(key))
    return "min";
  if (/(_date|^day)$/.test(key)) return "ISO date";
  if (/_ms$/.test(key)) return "ms since epoch";
  if (/ratio|coverage|fraction|share|drift|^previous$/.test(key))
    return "fraction";
  if (key === "level") return "level 0–5";
  return "";
}
// The same ordered cells drive the accessible detail table and UTF-8 export.
// An empty value alone cannot distinguish an unknown observation from empty text.
export function reportRows(r: Row) {
  const data: Row[] = [];
  const context = {
    from: r.from,
    to: r.to,
    timezone: r.timezone,
    area_filter: r.filters?.area ?? "",
    goal_filter: r.filters?.goal ?? "",
    plan_version: r.version ?? "",
    generated_at_ms: r.generated_at_ms,
  };
  function walk(
    value: any,
    path: string,
    field: string,
    day = "",
    id = "",
    units = "",
  ) {
    if (value != null && typeof value === "object") {
      const date =
        value.day ||
        value.local_date ||
        value.assessed_date ||
        value.observed_date ||
        value.due_date ||
        day;
      const source = value.id ?? id;
      for (const [key, v] of Object.entries(value))
        walk(
          v,
          path ? path + "." + key : key,
          Array.isArray(value) ? field : key,
          date,
          source,
          value.unit ?? units,
        );
    } else
      data.push({
        ...context,
        day,
        source_id: id,
        path,
        field,
        unit: path.includes("_shares_bp.")
          ? "basis points"
          : units && ["value", "previous"].includes(field)
            ? units
            : path.startsWith("distribution.areas.") && field === "target"
              ? "basis points"
              : unit(field),
        known: value != null,
        value: value ?? "",
      });
  }
  walk(r, "", "");
  return data;
}
