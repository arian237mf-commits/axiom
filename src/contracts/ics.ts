import type { RecordData as Row } from "./api";
export function parseIcs(text: string, zone: string) {
  const events = text
    .replace(/\r?\n[ \t]/g, "")
    .split("BEGIN:VEVENT")
    .slice(1);
  if (!events.length) throw Error("VEVENT");
  return events.flatMap<Row>((part, i) => {
    const raw = part.split("END:VEVENT")[0];
    if (/^(EXDATE|RDATE|RECURRENCE-ID)/m.test(raw))
      throw Error("UNSUPPORTED RRULE / EXDATE");
    const field = (k: string) =>
      raw
        .split(/\r?\n/)
        .find((l) => l.startsWith(k + ":") || l.startsWith(k + ";")) || "";
    const val = (k: string) => field(k).split(":").slice(1).join(":");
    const dt = (k: string) => {
      const x = val(k).match(/^(\d{4})(\d\d)(\d\d)(?:T(\d\d)(\d\d)00Z?)?$/);
      if (!x) throw Error(k);
      return [x.slice(1, 4).join("-"), x[4] ? x.slice(4, 6).join(":") : null];
    };
    const [a, b] = dt("DTSTART"),
      [c, d] = dt("DTEND");
    if (!val("UID") || !!b !== !!d) throw Error("UID / DATE");
    const data = {
      title: val("SUMMARY").replace(/\\([,;\\])/g, "$1"),
      start_date: a,
      start: b,
      end_date: c,
      end: d,
      all_day: +!b,
      fixed: 1,
      external_uid: val("UID"),
      timezone: val("DTSTART").endsWith("Z")
        ? "UTC"
        : field("DTSTART").match(/TZID=([^;:]+)/)?.[1] || zone,
    };
    const first = { table: "calendar_events", key: "$e" + i, data };
    if (!field("RRULE")) return [first];
    const frequency = val("RRULE").match(
      /^FREQ=(DAILY|WEEKLY|MONTHLY)(?:;INTERVAL=1)?$/,
    );
    if (
      !frequency ||
      raw.split(/\r?\n/).filter((l) => l.startsWith("RRULE")).length !== 1
    )
      throw Error("UNSUPPORTED RRULE");
    return [
      first,
      {
        table: "recurrence_rules",
        key: "$r" + i,
        data: {
          title: data.title,
          event_id: first.key,
          frequency: frequency[1].toLowerCase(),
          start_date: a,
          timezone: data.timezone,
        },
      },
    ];
  });
}
export function writeIcs(rows: Row[]) {
  const date = (ms: number) =>
    new Date(ms)
      .toISOString()
      .replace(/[-:]/g, "")
      .replace(/\.\d+Z/, "Z");
  return [
    "BEGIN:VCALENDAR",
    "VERSION:2.0",
    "PRODID:-//AXIOM//EN",
    ...rows.flatMap((e) => [
      "BEGIN:VEVENT",
      "UID:" +
        String(e.rule_id ? e.occurrence_key : e.external_uid || e.id).replace(
          /[\r\n]/g,
          "",
        ),
      "DTSTAMP:" + date(Date.now()),
      "SUMMARY:" +
        e.title.replace(/([,;\\])/g, "\\$1").replace(/[\r\n]+/g, "\\n"),
      ...["start", "end"].map(
        (k) =>
          "DT" +
          k.toUpperCase() +
          (e.all_day
            ? ";VALUE=DATE:" +
              new Intl.DateTimeFormat("sv-SE", { timeZone: e.timezone })
                .format(e[k + "_at_ms"])
                .replaceAll("-", "")
            : ":" + date(e[k + "_at_ms"])),
      ),
      "END:VEVENT",
    ]),
    "END:VCALENDAR",
    "",
  ].join("\r\n");
}
