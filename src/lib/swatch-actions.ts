import { resolve, type Swatch } from "@api/engine";
import { popupMenu } from "@api/native";
import { action } from "mobx";
import type { MouseEvent } from "react";

import { clipboardStore } from "./stores/clipboard-store";
import { colorStore } from "./stores/color-store";
import { savedStore } from "./stores/saved-store";

export interface SwatchAction {
  label: string;
  run: () => void;
}

export function swatchHandlers(
  swatch: Swatch,
  extras: readonly SwatchAction[] = [],
) {
  return {
    onClick: () => colorStore.activate(swatch),
    onContextMenu: action((event: MouseEvent) => {
      event.preventDefault();
      void openSwatchMenu(swatch, extras);
    }),
  };
}

async function openSwatchMenu(swatch: Swatch, extras: readonly SwatchAction[]) {
  const { hex, rgb, hsl, oklch } = resolve(swatch).formats;
  const copy = (text: string) => () => void clipboardStore.copy(text);
  const copies: SwatchAction[] = [
    { label: "Copy HEX", run: copy(hex) },
    { label: "Copy as RGB", run: copy(rgb) },
    { label: "Copy as HSL", run: copy(hsl) },
    { label: "Copy as OKLCH", run: copy(oklch) },
  ];
  const saving: SwatchAction = savedStore.find(hex)
    ? { label: "Remove from Saved", run: () => savedStore.remove(hex) }
    : { label: "Save Color", run: () => savedStore.add(swatch) };
  const actions = [...copies, saving, ...extras];

  const entries = actions.map(({ label }, index) => ({
    id: String(index),
    label,
  }));
  const chosen = await popupMenu([
    ...entries.slice(0, copies.length),
    "separator",
    ...entries.slice(copies.length),
  ]);
  if (chosen !== undefined) actions[Number(chosen)]?.run();
}
