import { it, expect } from "vitest";
import { periodStart } from "../src/contracts/period";
import { canonical, solar } from "../src/components/LocalDate";
it("aligns review dates with configured calendar and week start", () => {
  const g = { calendar: "gregory", week_start: 1 };
  expect(periodStart("2024-02-29", "monthly", g)).toBe("2024-02-01");
  expect(periodStart("2024-04-30", "quarterly", g)).toBe("2024-04-01");
  expect(periodStart("2024-01-07", "weekly", g)).toBe("2024-01-01");
  expect(periodStart("2024-01-07", "weekly", {})).toBe("2024-01-06");
  expect(periodStart("2024-03-20", "annual", {})).toBe("2024-03-20");
  expect(solar(periodStart("2024-09-09", "quarterly", {}))).toBe("1403-04-01");
});
it("round trips every local date across leap days, DST and Nowruz for 24 years", () => {
  for (let t = Date.UTC(2010, 0, 1); t < Date.UTC(2034, 0, 1); t += 86400000) {
    const iso = new Date(t).toISOString().slice(0, 10);
    expect(canonical(solar(iso))).toBe(iso);
  }
});
