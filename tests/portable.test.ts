import { expect, it } from "vitest";
import Papa from "papaparse";
import { csv } from "../src/components/Tools";
import { recordFields, recordMarkdown } from "../src/contracts/portable";
it("QA7.1 exports multilingual records with explicit nulls, units and safe spreadsheet cells", () => {
  const row = {
    id: "x",
    title: "ریاضی · عَرَبِيّ · Proof",
    raw_score: 0,
    max_score: null,
    value: 1,
    unit: "points",
    source: " =1+1",
    created_at_ms: 123,
    duration_seconds: 60,
    notes: "<tag>|\n**",
  };
  const fields = recordFields({
    records: { assessments: [row] },
    plan_keys: [{ key: "proof", kind: "goal", row_id: "y" }],
    schema: 9,
    timezone: "Asia/Tehran",
  });
  const output = csv(fields);
  expect(output.startsWith("\ufeff")).toBe(true);
  const data = Papa.parse<Record<string, string>>(output, {
    header: true,
  }).data;
  const item = (k: string) => data.find((r) => r.field === k);
  expect(item("title")?.value).toBe(row.title);
  expect(item("source")?.value).toBe("' =1+1");
  expect(item("raw_score")).toMatchObject({ value: "0", present: "true" });
  expect(item("max_score")).toMatchObject({
    value: "",
    present: "false",
    type: "null",
  });
  expect(item("value")?.unit).toBe("points");
  expect(item("duration_seconds")?.unit).toBe("s");
  expect(item("created_at_ms")?.unit).toBe("ms");
  expect(item("key")).toMatchObject({
    table: "plan_keys",
    id: "y",
    value: "proof",
  });
  const report = recordMarkdown(fields, true);
  expect(report).toContain(row.title);
  expect(report).toContain("&lt;tag&gt;\\|<br>");
  expect(report).toContain('dir="rtl"');
});
