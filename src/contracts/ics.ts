import type { RecordData as Row } from "./api";
const weekdays = ["SU", "MO", "TU", "WE", "TH", "FR", "SA"];
function compact(day: string) {
  return day.replaceAll("-", "");
}
function plus(day: string, n: number) {
  return new Date(Date.parse(day + "T12:00Z") + 86400000 * n)
    .toISOString()
    .slice(0, 10);
}
function span(e: Row) {
  return e.end_date
    ? (Date.parse(e.end_date) - Date.parse(e.start_date)) / 86400000
    : Number(!!e.all_day);
}
function parseStamp(value: string) {
  const m = value.match(/^(\d{4})(\d\d)(\d\d)(?:T(\d\d)(\d\d)00Z?)?$/);
  if (!m) throw Error("Unsupported date or time " + value);
  return {
    day: m.slice(1, 4).join("-"),
    clock: m[4] ? m.slice(4, 6).join(":") : null,
  };
}
function localEnd(date: string, zone: string) {
  const local = Date.parse(date + "T23:59:59Z");
  const formatter = new Intl.DateTimeFormat("sv-SE", {
    timeZone: zone,
    dateStyle: "short",
    timeStyle: "medium",
    hourCycle: "h23",
  });
  let instant = local;
  for (let i = 0; i < 4; i++) {
    const displayed = Date.parse(
      formatter.format(instant).replace(" ", "T") + "Z",
    );
    if (displayed === local) return utc(instant);
    instant += local - displayed;
  }
  throw Error("Unsupported timezone boundary");
}
function utc(ms: number) {
  return new Date(ms)
    .toISOString()
    .replace(/[-:]/g, "")
    .replace(/\.\d+Z/, "Z");
}
function until(value: string, zone: string, timed: boolean) {
  if (!timed) return parseStamp(value).day;
  const m = value.match(/^(\d{4})(\d\d)(\d\d)T(\d\d)(\d\d)(\d\d)Z$/);
  if (!m) throw Error("UNSUPPORTED RRULE UNTIL");
  const date = new Date(
    m.slice(1, 4).join("-") + "T" + m.slice(4).join(":") + "Z",
  );
  const day = new Intl.DateTimeFormat("sv-SE", { timeZone: zone }).format(date);
  if (value !== localEnd(day, zone)) throw Error("UNSUPPORTED RRULE UNTIL");
  return day;
}
export function parseIcs(text: string, zone: string) {
  if (text.length > 8388608) throw Error("LIMIT");
  const parts = text
    .replace(/\r?\n[ \t]/g, "")
    .split(/^BEGIN:VEVENT\r?$/m)
    .slice(1);
  if (!parts.length || parts.length > 10000) throw Error("VEVENT");
  const entries: Row[] = [],
    masters = new Map<string, Row>(),
    moves: Row[] = [];
  for (const part of parts) {
    if (!/^END:VEVENT\r?$/m.test(part)) throw Error("VEVENT");
    const lines = part.split("END:VEVENT")[0].split(/\r?\n/).filter(Boolean);
    if (
      lines.some((l) =>
        /^(RDATE|EXRULE|DURATION|STATUS:CANCELLED|BEGIN:)/i.test(l),
      )
    )
      throw Error("UNSUPPORTED RRULE or component");
    const all = (k: string) =>
      lines.filter((l) => l.split(/[;:]/, 1)[0].toUpperCase() === k);
    const field = (k: string) => {
      const matches = all(k);
      if (matches.length > 1) throw Error("Duplicate " + k);
      return matches[0] || "";
    };
    const value = (line: string) => line.slice(line.indexOf(":") + 1);
    const val = (k: string) => value(field(k));
    const tz = (line: string) =>
      value(line).endsWith("Z")
        ? "UTC"
        : line.match(/TZID=([^;:]+)/i)?.[1] || zone;
    const uid = val("UID"),
      a = parseStamp(val("DTSTART")),
      b = parseStamp(val("DTEND"));
    const timezone = tz(field("DTSTART"));
    if (!uid || !!a.clock !== !!b.clock || tz(field("DTEND")) !== timezone)
      throw Error("UID / DATE / TZID");
    const data = {
      title: val("SUMMARY").replace(/\\([,;\\nN])/g, (_, x) =>
        /[nN]/.test(x) ? "\n" : x,
      ),
      start_date: a.day,
      start: a.clock,
      end_date: b.day,
      end: b.clock,
      all_day: +!a.clock,
      fixed: 1,
      external_uid: uid,
      timezone,
    };
    if (field("RECURRENCE-ID")) {
      if (
        field("RRULE") ||
        all("EXDATE").length ||
        /;RANGE=/i.test(field("RECURRENCE-ID")) ||
        tz(field("RECURRENCE-ID")) !== timezone
      )
        throw Error("UNSUPPORTED RECURRENCE-ID");
      moves.push({ data, anchor: parseStamp(val("RECURRENCE-ID")) });
      continue;
    }
    if (masters.has(uid)) throw Error("Duplicate UID");
    const key = "$e" + entries.length,
      ruleKey = "$r" + entries.length;
    entries.push({ key, table: "calendar_events", data });
    masters.set(uid, { data, ruleKey: field("RRULE") ? ruleKey : null });
    if (!field("RRULE")) {
      if (all("EXDATE").length) throw Error("EXDATE without RRULE");
      continue;
    }
    const options = new Map<string, string>();
    for (const token of val("RRULE").toUpperCase().split(";")) {
      const pair = token.split("="),
        [k, v] = pair;
      if (
        pair.length !== 2 ||
        !v ||
        options.has(k) ||
        !["FREQ", "INTERVAL", "BYDAY", "UNTIL"].includes(k)
      )
        throw Error("UNSUPPORTED RRULE " + token);
      options.set(k, v);
    }
    const frequency = options.get("FREQ") || "",
      days = options
        .get("BYDAY")
        ?.split(",")
        .map((x) => weekdays.indexOf(x));
    if (
      !["DAILY", "WEEKLY", "MONTHLY"].includes(frequency) ||
      (options.get("INTERVAL") || "1") !== "1" ||
      (days &&
        (frequency !== "WEEKLY" ||
          days.includes(-1) ||
          !days.includes(new Date(a.day + "T12:00Z").getUTCDay())))
    )
      throw Error("UNSUPPORTED RRULE " + val("RRULE"));
    const end = options.get("UNTIL");
    entries.push({
      key: ruleKey,
      table: "recurrence_rules",
      data: {
        title: data.title,
        event_id: key,
        frequency: days ? "weekdays" : frequency.toLowerCase(),
        days: days?.join(",") ?? null,
        start_date: a.day,
        end_date: end ? until(end, timezone, !!a.clock) : null,
        timezone,
      },
    });
    for (const line of all("EXDATE")) {
      if (tz(line) !== timezone) throw Error("UNSUPPORTED EXDATE timezone");
      for (const v of value(line).split(",")) {
        const x = parseStamp(v);
        if (x.clock !== a.clock) throw Error("UNSUPPORTED EXDATE time");
        entries.push({
          table: "recurrence_exceptions",
          data: {
            rule_id: ruleKey,
            exception_type: "skip",
            occurrence_date: x.day,
          },
        });
      }
    }
  }
  for (const { data, anchor } of moves) {
    const m = masters.get(data.external_uid);
    if (
      !m?.ruleKey ||
      m.data.timezone !== data.timezone ||
      m.data.start !== anchor.clock ||
      data.all_day !== m.data.all_day ||
      (data.title && data.title !== m.data.title)
    )
      throw Error("UNSUPPORTED RECURRENCE-ID");
    entries.push({
      table: "recurrence_exceptions",
      data: {
        rule_id: m.ruleKey,
        exception_type: "move",
        occurrence_date: anchor.day,
        replacement_date: data.start_date,
        start: data.start,
        end: data.end,
        ...(span(data) !== span(m.data) ? { span_days: span(data) } : {}),
      },
    });
  }
  return entries;
}
export function parseCalendar(text: string): Row[] {
  const doc = JSON.parse(text);
  if (
    doc.kind !== "axiom.calendar" ||
    doc.version !== 1 ||
    !Array.isArray(doc.entries) ||
    doc.entries.length > 30000 ||
    doc.entries.some(
      (e: Row) =>
        ![
          "calendar_events",
          "recurrence_rules",
          "recurrence_exceptions",
        ].includes(e.table) || !e.data,
    )
  )
    throw Error("Invalid AXIOM calendar");
  return doc.entries;
}
export function writeIcs(rows: Row[]) {
  if (rows.some((v) => v.dormant))
    throw Error("Inactive exceptions require AXIOM JSON");
  const out = ["BEGIN:VCALENDAR", "VERSION:2.0", "PRODID:-//AXIOM//EN"];
  const items = rows.filter((r) => r.table === "calendar_events");
  const now = utc(Date.now());
  for (const item of items.length
    ? items
    : rows.map((e) => ({ key: e.id, data: e }))) {
    const e = item.data;
    const rules = rows.filter(
      (r) => r.table === "recurrence_rules" && r.data.event_id === item.key,
    );
    for (const [index, record] of (rules.length ? rules : [null]).entries()) {
      const rule = record?.data;
      if (rule?.paused || rule?.last_day)
        throw Error("Paused or month-end series require AXIOM JSON");
      const id =
        String(e.external_uid || e.id).replace(/[\r\n]/g, "") +
        (index ? "-axiom-segment-" + rule?.start_date : "");
      const head = [
        "BEGIN:VEVENT",
        "UID:" + id,
        "DTSTAMP:" + now,
        "SUMMARY:" +
          e.title.replace(/([,;\\])/g, "\\$1").replace(/[\r\n]+/g, "\\n"),
      ];
      out.push(...head);
      if (!e.start_date) {
        for (const k of ["start", "end"])
          out.push(
            "DT" +
              k.toUpperCase() +
              (e.all_day
                ? ";VALUE=DATE:" +
                  compact(
                    new Intl.DateTimeFormat("sv-SE", {
                      timeZone: e.timezone,
                    }).format(e[k + "_at_ms"]),
                  )
                : ":" + utc(e[k + "_at_ms"])),
          );
        out.push("END:VEVENT");
        continue;
      }
      const stamp = (k: string, d: string, t: string) =>
        k +
        (e.all_day
          ? ";VALUE=DATE:"
          : e.timezone === "UTC"
            ? ":"
            : ";TZID=" + e.timezone + ":") +
        compact(d) +
        (e.all_day
          ? ""
          : "T" +
            t.replace(":", "") +
            "00" +
            (e.timezone === "UTC" ? "Z" : ""));
      const dates = (day: string, x: Row = {}) => [
        stamp("DTSTART", day, x.start || e.start),
        stamp(
          "DTEND",
          plus(day, x.span_days ?? rule?.span_days ?? span(e)),
          x.end || rule?.end_clock || e.end,
        ),
      ];
      let day = rule?.start_date || e.start_date;
      if (rule?.frequency === "weekdays") {
        const days = String(rule.days).split(",").map(Number);
        if (!days.length || days.some((i) => !weekdays[i]))
          throw Error("BYDAY");
        while (!days.includes(new Date(day + "T12:00Z").getUTCDay()))
          day = plus(day, 1);
        if (rule.end_date && day > rule.end_date) throw Error("Empty series");
      }
      out.push(...dates(day));
      const exceptions = record
        ? rows
            .filter(
              (r) =>
                r.table === "recurrence_exceptions" &&
                r.data.rule_id === record.key,
            )
            .map((r) => r.data)
        : [];
      if (rule) {
        const freq =
          rule.frequency === "weekdays"
            ? "WEEKLY;BYDAY=" +
              rule.days
                .split(",")
                .map((i: string) => weekdays[Number(i)])
                .join(",")
            : rule.frequency.toUpperCase();
        out.push(
          "RRULE:FREQ=" +
            freq +
            (rule.end_date
              ? ";UNTIL=" +
                (e.all_day
                  ? compact(rule.end_date)
                  : localEnd(rule.end_date, e.timezone))
              : ""),
        );
        for (const x of exceptions)
          if (x.exception_type === "skip")
            out.push(stamp("EXDATE", x.occurrence_date, e.start));
      }
      out.push("END:VEVENT");
      for (const x of exceptions)
        if (x.exception_type === "move")
          out.push(
            ...head,
            stamp("RECURRENCE-ID", x.occurrence_date, e.start),
            ...dates(x.replacement_date, x),
            "END:VEVENT",
          );
    }
  }
  return [...out, "END:VCALENDAR", ""].join("\r\n");
}
