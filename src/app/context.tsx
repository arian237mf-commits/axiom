import {
  createContext,
  useContext,
  useRef,
  useEffect,
  type ReactNode,
} from "react";
import { catalog, type State, type RecordData } from "../contracts/api";
import { LocalDate } from "../components/LocalDate";
import { names } from "../locales/fa";
export type Row = RecordData;
export type Model = {
  busy: boolean;
  state: State;
  route: string;
  go: (r: string) => void;
  update: () => void;
  run: (op: string, p?: Row, read?: boolean) => Promise<any>;
  edit: (t: string, r?: Row) => void;
  fa: boolean;
  notify: (s: string) => void;
};
export const Context = createContext<Model>(null!);
export const label = (k: string, fa: boolean) =>
  fa && Object.hasOwn(names, k)
    ? names[k]
    : k.replaceAll("_", " ").replace(/^./, (a) => a.toUpperCase());
export function useApp() {
  const m = useContext(Context),
    { state, fa } = m;
  const prefs = state.settings;
  const tr = (f: string, e: string) => (fa ? f : e);
  const fmt = (iso: string) =>
    iso
      ? new Intl.DateTimeFormat(fa ? "fa-IR" : "en-GB", {
          calendar: prefs.calendar || "persian",
          year: "numeric",
          month: "short",
          day: "numeric",
          timeZone: "UTC",
        }).format(new Date(iso + "T12:00Z"))
      : "—";
  return {
    ...m,
    prefs,
    tr,
    fmt,
    l: (key: string) => label(key, fa),
    rows: (t: string): Row[] => state.data[t]?.items || [],
  };
}
export function Modal({
  children,
  close,
  title,
}: {
  children: ReactNode;
  close: () => void;
  title: string;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const d = ref.current!;
    if (d.showModal) d.showModal();
    else d.open = true;
    return () => d.close?.();
  }, []);
  return (
    <dialog ref={ref} aria-label={title} onCancel={close}>
      <div className="line">
        <h2>{title}</h2>
        <button
          type="button"
          className="push"
          onClick={close}
          aria-label="Close / بستن"
        >
          ×
        </button>
      </div>
      {children}
    </dialog>
  );
}
export function Field({
  name,
  kind = "text",
  required = false,
  value,
  onChange,
}: {
  name: string;
  kind?: string;
  required?: boolean;
  value: any;
  onChange: (v: any) => void;
}) {
  const { l, state, tr } = useApp();
  const props = {
    required,
    value: value ?? "",
    onChange: (
      e: React.ChangeEvent<
        HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement
      >,
    ) => onChange(e.target.value === "" ? null : e.target.value),
  };
  if (name === "checklist") {
    const items: string[] = value?.split(",").filter(Boolean) ?? [];
    return (
      <fieldset className="full">
        <legend>{l(name)}</legend>
        {["prerequisite", "concept", "example", "independent", "summary"].map(
          (k) => (
            <label key={k}>
              <input
                type="checkbox"
                checked={items.includes(k)}
                onChange={(e) =>
                  onChange(
                    (e.target.checked
                      ? [...items, k]
                      : items.filter((item) => item !== k)
                    ).join(",") || null,
                  )
                }
              />
              {l(k)}
            </label>
          ),
        )}
      </fieldset>
    );
  }
  const numeric = ["positive", "bp", "level", "int", "number"].includes(kind);
  return (
    <label className={["long", "json"].includes(kind) ? "full" : ""}>
      {l(name)}
      {required ? " *" : ""}
      {kind === "date" && state.settings.calendar !== "gregory" ? (
        <LocalDate {...{ value, onChange, required }} />
      ) : kind === "bool" && name === "independent" ? (
        <select
          value={value ?? ""}
          onChange={(e) =>
            onChange(e.target.value === "" ? null : Number(e.target.value))
          }
        >
          <option value="">{tr("نامشخص", "Unclassified")}</option>
          <option value="1">{tr("مستقل", "Independent")}</option>
          <option value="0">{tr("با کمک", "Assisted")}</option>
        </select>
      ) : kind == "bool" ? (
        <input
          type="checkbox"
          checked={!!value}
          onChange={(e) => onChange(+e.target.checked)}
        />
      ) : kind.startsWith("@") || kind.includes("|") ? (
        <select {...props}>
          <option value="">—</option>
          {kind.startsWith("@")
            ? state.options[kind.slice(1)]?.map((r) => (
                <option key={r.id} value={r.id}>
                  {r.title || r.id}
                </option>
              ))
            : kind.split("|").map((k) => (
                <option key={k} value={k}>
                  {l(k)}
                </option>
              ))}
        </select>
      ) : ["long", "json"].includes(kind) ? (
        <textarea rows={5} dir="auto" {...props} />
      ) : numeric ? (
        <input
          type="number"
          step={kind == "number" ? "any" : 1}
          min={
            kind == "positive"
              ? 1
              : ["level", "bp"].includes(kind)
                ? 0
                : undefined
          }
          max={kind == "level" ? 5 : kind == "bp" ? 10000 : undefined}
          {...props}
          onChange={(e) =>
            onChange(e.target.value === "" ? null : Number(e.target.value))
          }
        />
      ) : (
        <input
          type={kind}
          dir="auto"
          {...props}
          placeholder={
            kind == "date" ? tr("تاریخ میلادی", "ISO date") : undefined
          }
        />
      )}
    </label>
  );
}
export const internal = [
  "returned_on",
  "execution_state",
  "start_at_ms",
  "end_at_ms",
  "focus_session_id",
  "occurrence_key",
  "converted_project_id",
  "due_at_ms",
  "completed_at_ms",
  "stage",
  "policy_version",
];
export function optionsFor(tables: string[]) {
  return [
    ...new Set(
      tables.flatMap((t) =>
        Object.values(catalog[t]?.fields || {})
          .map((f) => f.kind)
          .filter((k) => k.startsWith("@"))
          .map((k) => k.slice(1)),
      ),
    ),
  ];
}
