import {
  nudge,
  parse,
  resolve,
  type Channel,
  type Oklch,
  type Resolved,
} from "@api/engine";
import { action, compareStructural, computed, observableRef } from "mobx";

import { historyStore } from "./history-store";

const INITIAL: Oklch = parse("#d4d4d8") ?? { l: 0.87, c: 0, h: 0 };
const NUDGE_STEP: Record<Channel, number> = { l: 0.003, c: 0.002, h: 1 };
const SETTLE_DELAY_MS = 600;
const UNDO_LIMIT = 200;

class ColorStore {
  @observableRef accessor intent = INITIAL;
  @observableRef accessor settled = INITIAL;
  private undoStack: Oklch[] = [];
  private redoStack: Oklch[] = [];
  private settleTimer: number | undefined;

  @computed
  get resolved(): Resolved {
    return resolve(this.intent);
  }

  @computed
  get hex(): string {
    return this.resolved.hex;
  }

  @action
  activate(color: Oklch) {
    this.revisit(color);
    historyStore.record(this.intent);
  }

  @action
  revisit(color: Oklch) {
    this.settle();
    const target = keepHue(color, this.intent);
    if (isSameHex(target, this.intent)) return;
    this.pushUndo();
    this.intent = target;
    this.settled = target;
  }

  @action
  preview(color: Oklch) {
    const target = keepHue(color, this.settled);
    this.adjust(isSameHex(target, this.settled) ? this.settled : target);
  }

  @action
  setChannel(channel: Channel, value: number) {
    this.adjust({ ...this.intent, [channel]: value });
  }

  @action
  nudge(channel: Channel, steps: number) {
    this.adjust(nudged(this.intent, this.resolved, channel, steps));
    this.settleSoon();
  }

  @action
  settle() {
    window.clearTimeout(this.settleTimer);
    if (compareStructural(this.intent, this.settled)) return;
    this.pushUndo();
    this.settled = this.intent;
    historyStore.record(this.intent);
  }

  settleSoon() {
    window.clearTimeout(this.settleTimer);
    this.settleTimer = window.setTimeout(() => this.settle(), SETTLE_DELAY_MS);
  }

  @action
  revert() {
    this.adjust(this.settled);
  }

  @action
  undo() {
    this.settle();
    this.travel(this.undoStack, this.redoStack);
  }

  @action
  redo() {
    this.settle();
    this.travel(this.redoStack, this.undoStack);
  }

  @action
  restore(color: Oklch) {
    this.intent = color;
    this.settled = color;
  }

  private adjust(color: Oklch) {
    window.clearTimeout(this.settleTimer);
    this.intent = color;
  }

  private pushUndo() {
    this.undoStack = [...this.undoStack, this.settled].slice(-UNDO_LIMIT);
    this.redoStack = [];
  }

  private travel(from: Oklch[], to: Oklch[]) {
    const target = from.pop();
    if (!target) return;
    to.push(this.settled);
    this.restore(target);
  }
}

function keepHue({ l, c, h }: Oklch, current: Oklch): Oklch {
  return { l, c, h: c === 0 ? current.h : h };
}

function isSameHex(a: Oklch, b: Oklch): boolean {
  return resolve(a).hex === resolve(b).hex;
}

function nudged(
  intent: Oklch,
  { hex, maxChroma }: Resolved,
  channel: Channel,
  steps: number,
): Oklch {
  const delta = steps * NUDGE_STEP[channel];
  // lowering chroma from outside the gamut should show from the first press
  const start =
    channel === "c" && steps < 0
      ? { ...intent, c: Math.min(intent.c, maxChroma) }
      : intent;

  let next = nudge(start, channel, delta);
  // dark 8-bit levels are wider than one step
  while (
    channel === "l" &&
    next.l > 0 &&
    next.l < 1 &&
    resolve(next).hex === hex
  ) {
    next = nudge(next, channel, delta);
  }
  return next;
}

export const colorStore = new ColorStore();
