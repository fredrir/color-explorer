import { CHROMA_MAX, type Oklch } from "@api/engine";
import { onMenu } from "@api/native";
import * as v from "valibot";

import { commands } from "./commands";
import { listenForInput } from "./global-input";
import { persist } from "./persist";
import { colorStore } from "./stores/color-store";
import { historyStore } from "./stores/history-store";
import { pickerStore } from "./stores/picker-store";
import { savedStore } from "./stores/saved-store";
import { uiStore, viewIds } from "./stores/ui-store";

const Color = v.object({
  l: v.pipe(v.number(), v.minValue(0), v.maxValue(1)),
  c: v.pipe(v.number(), v.minValue(0), v.maxValue(CHROMA_MAX)),
  h: v.pipe(v.number(), v.minValue(0), v.maxValue(360)),
});
const Colors = v.array(Color);
const View = v.picklist(viewIds);

export async function startSession() {
  await Promise.all([
    persist(
      "color",
      Color,
      () => colorStore.settled,
      (color) => colorStore.restore(color),
    ),
    persist(
      "view",
      View,
      () => uiStore.view,
      (view) => uiStore.setView(view),
    ),
    persist(
      "saved",
      Colors,
      () => savedStore.swatches.map(toColor),
      (colors) => savedStore.restore(colors),
    ),
    persist(
      "history",
      Colors,
      () => historyStore.swatches.map(toColor),
      (colors) => historyStore.restore(colors),
    ),
    pickerStore.detect(),
  ]);

  listenForInput();
  onMenu((action) => commands[action]());
}

function toColor({ l, c, h }: Oklch): Oklch {
  return { l, c, h };
}
