import { invoke } from "@tauri-apps/api/core";
import { z } from "zod";
import raw from "./catalog.json";
export type RecordData = Record<string, any>;
export type Field = { kind: string; required: boolean };
export const catalog: Record<
  string,
  { internal: boolean; fields: Record<string, Field> }
> = raw;
export const stateSchema = z
  .object({
    today: z.iso.date(),
    now: z.number(),
    revision: z.number().int(),
    settings: z.record(z.string(), z.any()),
    demo: z.boolean(),
    data: z.record(
      z.string(),
      z.object({
        items: z.array(z.record(z.string(), z.any())),
        total: z.number(),
      }),
    ),
    options: z.record(
      z.string(),
      z.array(z.object({ id: z.string(), title: z.string().nullable() })),
    ),
  })
  .catchall(z.any());
export type State = z.infer<typeof stateSchema>;
export type Command = {
  op: string;
  request_id: string;
  expected_revision?: number;
  payload: RecordData;
};
export async function api(
  op: string,
  payload: RecordData = {},
  expected_revision?: number,
) {
  const request: Command = {
    op,
    payload,
    request_id: crypto.randomUUID(),
    expected_revision,
  };
  return invoke<any>("dispatch", { request });
}

export function fields(t: string, r: RecordData) {
  return Object.fromEntries(
    Object.keys(catalog[t].fields)
      .filter((k) => !catalog[t].fields[k].kind.startsWith("@"))
      .map((k) => [k, r[k]]),
  );
}
