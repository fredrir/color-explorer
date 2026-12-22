import type { Oklch, Swatch } from "@api/engine";
import { toSwatch } from "@lib/swatch";
import { action, observableRef } from "mobx";

export const HISTORY_LIMIT = 10;

class HistoryStore {
  @observableRef accessor swatches: readonly Swatch[] = [];

  @action
  record(color: Oklch) {
    const latest = toSwatch(color);
    const older = this.swatches.filter(({ hex }) => hex !== latest.hex);
    this.swatches = [latest, ...older].slice(0, HISTORY_LIMIT);
  }

  @action
  restore(colors: readonly Oklch[]) {
    this.swatches = colors.slice(0, HISTORY_LIMIT).map(toSwatch);
  }
}

export const historyStore = new HistoryStore();
