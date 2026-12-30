import { harmonies, type Harmony, type Oklch } from "@api/engine";
import { action, computed, observableRef } from "mobx";

import { colorStore } from "./color-store";

const FIRST_VARIATION_LIMIT = 1_000_000;

class HarmonyStore {
  @observableRef accessor varied: { base: Oklch; variation: number } | null =
    null;
  private nextVariation = Math.floor(Math.random() * FIRST_VARIATION_LIMIT);

  @computed
  get sets(): Harmony[] {
    const base = colorStore.intent;
    return harmonies(
      base,
      this.varied?.base === base ? this.varied.variation : undefined,
    );
  }

  @action
  vary() {
    this.varied = {
      base: colorStore.intent,
      variation: this.nextVariation++,
    };
  }
}

export const harmonyStore = new HarmonyStore();
