import { useEffect, useState } from "react";
import { toGregorian, toJalaali, isValidJalaaliDate } from "jalaali-js";
const format = (...v: number[]) =>
  v.map((x) => String(x).padStart(2, "0")).join("-");
export function solar(iso?: string) {
  if (!iso) return "";
  const [y, m, d] = iso.split("-").map(Number);
  const { jy, jm, jd } = toJalaali(y, m, d);
  return format(jy, jm, jd);
}
export function canonical(s: string) {
  const normalized = s
    .trim()
    .replace(/[۰-۹٠-٩]/g, (x) => String(x.charCodeAt(0) % 16))
    .replaceAll("/", "-");
  if (!/^\d{4}-\d{1,2}-\d{1,2}$/.test(normalized)) return null;
  const [y, m, d] = normalized.split("-").map(Number);
  if (!isValidJalaaliDate(y, m, d)) return null;
  const { gy, gm, gd } = toGregorian(y, m, d);
  return gy >= 1900 && gy <= 2200 ? format(gy, gm, gd) : null;
}
export function LocalDate({
  value,
  onChange,
  required,
}: {
  value?: string;
  onChange: (v: string | null) => void;
  required: boolean;
}) {
  const [text, set] = useState(() => solar(value));
  useEffect(() => set(solar(value)), [value]);
  const bad = text !== "" && !canonical(text);
  return (
    <>
      <input
        dir="ltr"
        aria-invalid={bad}
        value={text}
        required={required}
        placeholder="۱۴۰۵/۰۱/۰۱"
        onChange={(e) => {
          const v = e.target.value;
          set(v);
          const iso = canonical(v);
          e.target.setCustomValidity(
            v && !iso ? "تاریخ شمسی نامعتبر · Invalid solar date" : "",
          );
          if (iso || !v) onChange(iso);
        }}
      />
      {bad && <small className="danger">YYYY/MM/DD · شمسی</small>}
    </>
  );
}
