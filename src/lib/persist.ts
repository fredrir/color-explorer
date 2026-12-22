import { readStore, writeStore } from "@api/native";
import { compareStructural, reaction, runInAction } from "mobx";
import * as v from "valibot";

export async function persist<Schema extends v.GenericSchema>(
  key: string,
  schema: Schema,
  snapshot: () => v.InferOutput<Schema>,
  restore: (value: v.InferOutput<Schema>) => void,
): Promise<void> {
  const stored = await readStore(key).catch(() => undefined);
  const parsed = v.safeParse(schema, stored);
  if (parsed.success) runInAction(() => restore(parsed.output));

  reaction(
    snapshot,
    (value) => void writeStore(key, value).catch(console.error),
    { equals: compareStructural },
  );
}
