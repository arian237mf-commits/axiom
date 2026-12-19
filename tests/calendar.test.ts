import { it, expect } from "vitest";
import { parseIcs, writeIcs, parseCalendar } from "../src/contracts/ics";
const ics = [
  "BEGIN:VCALENDAR",
  "BEGIN:VEVENT",
  "UID:test",
  "SUMMARY:Class",
  "DTSTART;TZID=Asia/Tehran:20270102T230000",
  "DTEND;TZID=Asia/Tehran:20270103T001500",
  "RRULE:FREQ=WEEKLY;BYDAY=SA,MO",
  "EXDATE;TZID=Asia/Tehran:20270104T230000",
  "END:VEVENT",
  "END:VCALENDAR",
].join("\r\n");
it("keeps UID, timezone, weekday mask, skip and moved exception", () => {
  const entries = parseIcs(ics, "UTC");
  entries.push({
    table: "recurrence_exceptions",
    data: {
      rule_id: entries[1].key,
      exception_type: "move",
      occurrence_date: "2027-01-09",
      replacement_date: "2027-01-10",
      start: "23:45",
      end: "00:45",
    },
  });
  entries[1].data.end_date = "2027-02-01";
  expect(parseIcs(writeIcs(entries), "UTC")).toEqual(entries);
  expect(
    parseCalendar(
      JSON.stringify({ kind: "axiom.calendar", version: 1, entries }),
    ),
  ).toEqual(entries);
});
it("rejects unsupported repeat patterns and mismatched clocks", () => {
  for (const v of [
    "FREQ=YEARLY",
    "FREQ=WEEKLY;INTERVAL=2",
    "FREQ=MONTHLY;BYDAY=-1MO",
    "FREQ=DAILY;COUNT=2",
  ])
    expect(() =>
      parseIcs(ics.replace("FREQ=WEEKLY;BYDAY=SA,MO", v), "UTC"),
    ).toThrow();
  expect(() =>
    parseIcs(
      ics.replace("DTEND;TZID=Asia/Tehran", "DTEND;TZID=Europe/Paris"),
      "UTC",
    ),
  ).toThrow();
});
it("QA51 split series preserve UID and cross-date exception duration", () => {
  const entries = parseIcs(ics, "UTC");
  entries[1].data.end_date = "2027-01-08";
  entries.push({
    table: "recurrence_rules",
    key: "$local",
    data: {
      ...entries[1].data,
      start_date: "2027-01-09",
      end_date: null,
      span_days: 2,
      end_clock: "01:15",
    },
  });
  entries.push({
    table: "recurrence_exceptions",
    data: {
      rule_id: "$local",
      exception_type: "move",
      occurrence_date: "2027-01-11",
      replacement_date: "2027-01-12",
      start: "14:00",
      end: "15:00",
      span_days: 0,
    },
  });
  const text = writeIcs(entries);
  const copied = parseIcs(text, "UTC");
  expect(
    copied
      .filter((r) => r.table === "calendar_events")
      .map((r) => r.data.external_uid),
  ).toEqual(["test", "test-axiom-segment-2027-01-09"]);
  expect(copied.at(-1)?.data.span_days).toBe(0);
  expect(parseIcs(writeIcs(copied), "UTC")).toEqual(copied);
  expect(() =>
    parseIcs(
      text.replace("RECURRENCE-ID;", "RECURRENCE-ID;RANGE=THISANDFUTURE;"),
      "UTC",
    ),
  ).toThrow(/UNSUPPORTED/);
});
