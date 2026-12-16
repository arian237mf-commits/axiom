import { useApp } from "../app/context";
export function download(name: string, value: unknown) {
  const data =
    typeof value === "string" ? value : JSON.stringify(value, null, 2);
  const a = document.createElement("a");
  a.href = URL.createObjectURL(
    new Blob([data], { type: "application/octet-stream" }),
  );
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 30000);
}
export function Upload({
  label,
  accept,
  read,
}: {
  label: string;
  accept: string;
  read: (s: string) => void;
}) {
  const { notify } = useApp();
  return (
    <label>
      {label}
      <input
        type="file"
        accept={accept}
        onChange={async (e) => {
          const f = e.target.files?.[0];
          if (!f) return;
          if (f.size > 8000000) {
            notify("LIMIT");
            return;
          }
          try {
            await read(await f.text());
          } catch {
            notify("INVALID_FILE");
          }
          e.target.value = "";
        }}
      />
    </label>
  );
}
