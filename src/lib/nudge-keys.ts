import type { Channel } from "@api/engine";

import { colorStore } from "./stores/color-store";

const LARGE_STEPS = 10;

const DIRECTIONS: Record<string, 1 | -1> = {
  ArrowUp: 1,
  ArrowRight: 1,
  ArrowDown: -1,
  ArrowLeft: -1,
};

type KeyPress = Pick<
  KeyboardEvent,
  "key" | "altKey" | "ctrlKey" | "metaKey" | "shiftKey" | "preventDefault"
>;

export function nudgeWithArrows(
  event: KeyPress,
  channel: Channel = channelFor(event),
) {
  const direction = DIRECTIONS[event.key];
  if (!direction || event.ctrlKey || event.metaKey) return;
  event.preventDefault();
  colorStore.nudge(channel, direction * (event.shiftKey ? LARGE_STEPS : 1));
}

function channelFor({ key, altKey }: KeyPress): Channel {
  if (key === "ArrowUp" || key === "ArrowDown") return "l";
  return altKey ? "h" : "c";
}
