import type { Formats } from "@api/engine";
import type { MenuAction } from "@api/native";
import { action } from "mobx";

import { clipboardStore } from "./stores/clipboard-store";
import { colorStore } from "./stores/color-store";
import { harmonyStore } from "./stores/harmony-store";
import { hexDraftStore } from "./stores/hex-draft-store";
import { pickerStore } from "./stores/picker-store";
import { savedStore } from "./stores/saved-store";
import { uiStore } from "./stores/ui-store";
import { isTextField } from "./text-field";

export const commands: Record<MenuAction, () => void> = {
  undo: () => {
    if (isTextField(document.activeElement)) document.execCommand("undo");
    else colorStore.undo();
  },
  redo: () => {
    if (isTextField(document.activeElement)) document.execCommand("redo");
    else colorStore.redo();
  },
  pick: () => {
    hexDraftStore.finish();
    void pickerStore.pick();
  },
  save: () => savedStore.addActive(),
  "vary-harmonies": () => {
    if (uiStore.view === "harmony") harmonyStore.vary();
  },
  "copy-hex": () => copyActive("hex"),
  "copy-rgb": () => copyActive("rgb"),
  "copy-hsl": () => copyActive("hsl"),
  "copy-oklch": () => copyActive("oklch"),
  "view-solid": () => uiStore.setView("solid"),
  "view-context": () => uiStore.setView("context"),
  "view-scale": () => uiStore.setView("scale"),
  "view-harmony": () => uiStore.setView("harmony"),
  "view-samples": () => uiStore.setView("samples"),
};

const copyActive = action((format: keyof Formats) => {
  void clipboardStore.copy(colorStore.resolved.formats[format]);
});
