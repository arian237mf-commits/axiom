import React from "react";
import { it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { Modal, optionsFor } from "../src/app/context";
it("names a dialog and resolves links", () => {
  render(
    <Modal title="کتاب" close={() => {}}>
      ملک
    </Modal>,
  );
  expect(screen.getByRole("dialog").getAttribute("aria-label")).toEqual("کتاب");
  expect(optionsFor(["resources"])).toEqual([]);
});
import { Markdown } from "../src/features/Learning";
import { parseIcs, writeIcs } from "../src/contracts/ics";
it("sanitizes hostile content and renders math offline", () => {
  const v = render(
    <Markdown
      text={"کَتاب $x^2$ <script>alert(1)</script> ![x](http://example.test/x)"}
    />,
  );
  expect(v.container.querySelector("script,img")).toBeNull();
  expect(v.container.querySelector(".katex")).toBeTruthy();
});
it("calendar format round trip", () => {
  const text = writeIcs([
    { id: "a", title: "امتحان", start_at_ms: 60000, end_at_ms: 120000 },
  ]);
  expect(parseIcs(text, "UTC")[0].data.start).toBe("00:01");
  expect(
    parseIcs(text.replace("DTSTART", "RRULE:FREQ=WEEKLY\r\nDTSTART"), "UTC")[1]
      .data.frequency,
  ).toEqual("weekly");
  expect(() =>
    parseIcs(
      text.replace("DTSTART", "RRULE:FREQ=DAILY;COUNT=7\r\nDTSTART"),
      "UTC",
    ),
  ).toThrow();
});
import { solar, canonical } from "../src/components/LocalDate";
it("leap Nowruz date with Persian and Arabic numerals", () => {
  expect(canonical("۱۴۰۳/۱۲/٣٠")).toBe("2025-03-20");
  expect(solar("2025-03-21")).toBe("1404-01-01");
  expect(canonical("۱۴۰۴/۱۲/۳۰")).toBeNull();
});
import { printableReview } from "../src/contracts/review";
it("prints Persian review snapshots without parsing active user content", () => {
  const rendered = printableReview(
    {
      notes: "<img src=x onerror=alert(1)>",
      snapshot_json: JSON.stringify({
        series: [{ day: "2026-12-01", seconds: 180 }],
        distribution: { seconds: 180 },
      }),
    },
    true,
  );
  const doc = new DOMParser().parseFromString(rendered, "text/html");
  expect(doc.documentElement.dir).toBe("rtl");
  expect(doc.querySelector("img,script")).toBeNull();
  expect(doc.querySelector("tbody")!.textContent).toContain("3.0");
  expect(doc.querySelector("dl")!.textContent).toContain("<img");
});
import { csv } from "../src/components/Tools";
it("neutralizes spreadsheet formulas without corrupting Arabic marks", () => {
  const data = csv([{ v: " =3+4" }, { v: "@cell" }, { v: "عَرَبِيّ" }]);
  expect(data).toContain("' =3+4");
  expect(data).toContain("'@cell");
  expect(data).toContain("عَرَبِيّ");
});
