import { canonical, solar } from "../components/LocalDate";
export function periodStart(
  to: string,
  kind: string,
  settings: { calendar?: string; week_start?: number },
): string {
  if (!to || kind === "daily") return to;
  if (kind === "weekly") {
    const d = new Date(to + "T12:00Z");
    d.setUTCDate(
      d.getUTCDate() - ((7 + d.getUTCDay() - (settings.week_start ?? 6)) % 7),
    );
    return d.toISOString().slice(0, 10);
  }
  const local = settings.calendar !== "gregory";
  const [year, month] = (local ? solar(to) : to).split("-").map(Number);
  const m =
    kind === "annual"
      ? 1
      : kind === "quarterly"
        ? Math.floor((month - 1) / 3) * 3 + 1
        : month;
  const first = year + "-" + String(m).padStart(2, "0") + "-01";
  return local ? (canonical(first) ?? to) : first;
}
