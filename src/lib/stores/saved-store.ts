import type { Oklch, Swatch } from "@api/engine";
import { toSwatch } from "@lib/swatch";
import { action, computed, observableRef } from "mobx";

import { colorStore } from "./color-store";

class SavedStore {
  @observableRef accessor swatches: readonly Swatch[] = [];

  @computed
  get active(): Swatch | undefined {
    return this.find(colorStore.hex);
  }

  find(hex: string): Swatch | undefined {
    return this.swatches.find((swatch) => swatch.hex === hex);
  }

  @action
  add(color: Oklch) {
    const added = toSwatch(color);
    if (!this.find(added.hex)) this.swatches = [added, ...this.swatches];
  }

  @action
  remove(hex: string) {
    this.swatches = this.swatches.filter((swatch) => swatch.hex !== hex);
  }

  @action
  addActive() {
    this.add(colorStore.intent);
  }

  @action
  toggleActive() {
    if (this.active) this.remove(this.active.hex);
    else this.addActive();
  }

  @action
  restore(colors: readonly Oklch[]) {
    this.swatches = colors.map(toSwatch);
  }
}

export const savedStore = new SavedStore();
