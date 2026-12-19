import Papa from "papaparse";
import type { RecordData as Row } from "./api";

const columns = [
  "front",
  "back",
  "tags",
  "language_id",
  "language_code",
  "skill_id",
  "skill",
  "resource_id",
  "resource",
  "active",
];
// Escape spreadsheet formulas reversibly. Never strip a literal apostrophe from third-party files.
const risky = /^[\s\uFEFF]*[=+@-]|^[\t\r']/;
export function encodeCards(cards: Row[]) {
  return (
    "\ufeff" +
    Papa.unparse(
      {
        fields: ["axiom_format", ...columns],
        data: cards.map((card) => [
          "cards-1",
          ...columns.map((key) => {
            const value = String(card[key] ?? "");
            return risky.test(value) ? "'" + value : value;
          }),
        ]),
      },
      { quotes: true },
    )
  );
}
export function decodeCards(text: string): Row[] {
  const parsed = Papa.parse<Record<string, string>>(
    text.replace(/^\ufeff/, ""),
    { header: true, delimiter: ",", skipEmptyLines: true },
  );
  if (
    parsed.errors.length ||
    Object.keys(parsed.meta.renamedHeaders ?? {}).length ||
    !parsed.data.length ||
    parsed.data.length > 10000
  )
    throw Error("CSV");
  return parsed.data.map((row) => {
    if (row.axiom_format && row.axiom_format !== "cards-1") throw Error("CSV");
    const data: Row = {};
    for (const key of columns) {
      const v = row[key];
      data[key] = v
        ? row.axiom_format === "cards-1" &&
          v.startsWith("'") &&
          risky.test(v.slice(1))
          ? v.slice(1)
          : v
        : null;
    }
    if (
      !data.front?.trim() ||
      !data.back?.trim() ||
      !["0", "1", null].includes(data.active)
    )
      throw Error("CSV");
    data.active =
      data.active === null
        ? row.axiom_format
          ? null
          : 1
        : Number(data.active);
    return data;
  });
}
