import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Menu } from "@tauri-apps/api/menu";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { LazyStore } from "@tauri-apps/plugin-store";

const MENU_ACTIONS = [
  "undo",
  "redo",
  "pick",
  "save",
  "vary-harmonies",
  "copy-hex",
  "copy-rgb",
  "copy-hsl",
  "copy-oklch",
  "view-solid",
  "view-context",
  "view-scale",
  "view-harmony",
  "view-samples",
] as const;

export type MenuAction = (typeof MENU_ACTIONS)[number];

export interface MenuEntry {
  id: string;
  label: string;
  disabled?: boolean;
}

interface Oklch {
  l: number;
  c: number;
  h: number;
}

const SELECTION_GRACE_MS = 100;

const store = new LazyStore("store.json");

export function onMenu(handler: (action: MenuAction) => void): void {
  if (!isTauri()) return;
  void listen<unknown>("menu", ({ payload }) => {
    if (isMenuAction(payload)) handler(payload);
  });
}

export async function samplerSupported(): Promise<boolean> {
  return isTauri() && (await invoke<unknown>("sampler_supported")) === true;
}

export async function pickScreenColor(): Promise<Oklch | undefined> {
  if (!isTauri()) return undefined;
  const color = await invoke<unknown>("pick_screen_color");
  return isOklch(color) ? color : undefined;
}

export async function copyText(text: string): Promise<void> {
  await (isTauri() ? writeText(text) : navigator.clipboard.writeText(text));
}

export async function readStore(key: string): Promise<unknown> {
  return isTauri() ? await store.get<unknown>(key) : undefined;
}

export async function writeStore(key: string, value: unknown): Promise<void> {
  if (isTauri()) await store.set(key, value);
}

export async function popupMenu(
  entries: (MenuEntry | "separator")[],
): Promise<string | undefined> {
  if (!isTauri()) return undefined;

  // Promise.withResolvers would raise the minimum macOS from 13.3 to 14.4
  let select: (id: string | undefined) => void = () => undefined;
  const selection = new Promise<string | undefined>((resolve) => {
    select = resolve;
  });
  const menu = await Menu.new({
    items: entries.map((entry) =>
      entry === "separator"
        ? { item: "Separator" }
        : {
            text: entry.label,
            enabled: !entry.disabled,
            action: () => select(entry.id),
          },
    ),
  });

  try {
    await menu.popup();
    void nextInput().then(() =>
      setTimeout(select, SELECTION_GRACE_MS, undefined),
    );
    return await selection;
  } finally {
    await menu.close();
  }
}

// Tauri reports no dismissal, but the page only gets input again once the menu is gone.
function nextInput(): Promise<void> {
  return new Promise((resolve) => {
    const input = new AbortController();
    for (const type of ["pointermove", "pointerdown", "keydown"]) {
      window.addEventListener(
        type,
        () => {
          input.abort();
          resolve();
        },
        { capture: true, signal: input.signal },
      );
    }
  });
}

function isMenuAction(value: unknown): value is MenuAction {
  return MENU_ACTIONS.some((action) => action === value);
}

function isOklch(value: unknown): value is Oklch {
  return (
    typeof value === "object" &&
    value !== null &&
    "l" in value &&
    typeof value.l === "number" &&
    "c" in value &&
    typeof value.c === "number" &&
    "h" in value &&
    typeof value.h === "number"
  );
}
