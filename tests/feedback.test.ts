import { it, expect } from "vitest";
import Papa from "papaparse";
import { reportRows } from "../src/contracts/analytics";
import { printableReview, reviewMarkdown } from "../src/contracts/review";
import { csv } from "../src/components/Tools";
const report = {
  from: "2026-03-19",
  to: "2026-03-21",
  timezone: "Asia/Tehran",
  filters: { goal: "g", area: "a" },
  version: "v",
  generated_at_ms: 2,
  allocation: [{ id: "a", title: "جبر · عَرَبِيّ · Series", ratio: 2.25 }],
  distribution: { seconds: 60 },
  totals: { actual_seconds: 60 },
  series: [
    { day: "2026-03-19", seconds: null },
    { day: "2026-03-20", seconds: 0 },
    { day: "2026-03-21", seconds: 60, base: 12, adjusted: 10 },
  ],
  risks: [
    { title: "برهان", due_date: "2026-03-21", reasons: ["target_outstanding"] },
  ],
};
it("QA7 exports identical scoped cells with unknowns, zeros and raw ratios", () => {
  const rows = reportRows(report);
  const parsed = Papa.parse<Record<string, string>>(csv(rows), {
    header: true,
  });
  expect(parsed.errors).toEqual([]);
  expect(parsed.data.length).toBe(rows.length);
  for (const [i, r] of parsed.data.entries()) {
    expect(r.value).toBe(String(rows[i].value));
    expect(r.timezone).toBe(report.timezone);
    expect(r.goal_filter).toBe("g");
    expect(r.area_filter).toBe("a");
  }
  expect(parsed.data.find((x) => x.path === "series.0.seconds")).toMatchObject({
    value: "",
    known: "false",
    unit: "s",
  });
  expect(parsed.data.find((x) => x.path === "series.1.seconds")).toMatchObject({
    value: "0",
    known: "true",
    unit: "s",
  });
  expect(
    parsed.data.find((x) => x.path === "allocation.0.ratio"),
  ).toMatchObject({ source_id: "a", value: "2.25", unit: "fraction" });
});
it("QA7 printable review formats use the saved snapshot, RTL and escaped mixed text", () => {
  const entry = {
    snapshot_json: JSON.stringify(report),
    version_no: 2,
    notes: "<img src=x> | عَرَبِيّ English",
    next_action: "معادله",
  };
  for (const text of [
    printableReview(entry, true),
    reviewMarkdown(entry, true),
  ]) {
    for (const x of [
      'dir="rtl"',
      "عَرَبِيّ English",
      "معادله",
      "برهان",
      "2026-03-20",
      "Asia/Tehran",
      "&lt;img",
    ])
      expect(text).toContain(x);
    expect(text).not.toContain("<img");
  }
});
