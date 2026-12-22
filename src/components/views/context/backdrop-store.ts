import { parse, resolve, type Oklch, type Resolved } from "@api/engine";
import { persist } from "@lib/persist";
import { isShorthandHex } from "@lib/shorthand-hex";
import { action, computed, observable, observableRef } from "mobx";
import * as v from "valibot";

export class Backdrop {
  @observableRef accessor chosen: Oklch | undefined;
  @observable accessor draft: string | null = null;
  private readonly fallback: Oklch;
  private chosenBeforeEdit: Oklch | undefined;

  constructor(fallback: Oklch) {
    this.fallback = fallback;
  }

  readonly commitOnUnmount = () => () => this.commitEdit();

  @computed
  get resolved(): Resolved {
    return resolve(this.chosen ?? this.fallback);
  }

  @action
  apply(input: string) {
    this.chosen = parse(input) ?? this.chosen;
  }

  @action
  beginEdit() {
    this.chosenBeforeEdit = this.chosen;
  }

  @action
  edit(input: string) {
    this.draft = input;
    // "#181" is usually the start of "#18181b", so shorthand waits for commit
    if (!isShorthandHex(input)) this.apply(input);
  }

  @action
  commitEdit() {
    if (this.draft !== null) this.apply(this.draft);
    this.draft = null;
  }

  @action
  cancelEdit() {
    this.chosen = this.chosenBeforeEdit;
    this.draft = null;
  }
}

class BackdropStore {
  readonly light = new Backdrop({ l: 1, c: 0, h: 0 });
  readonly dark = new Backdrop({ l: 0.178, c: 0, h: 0 });

  constructor() {
    void persist(
      "context-backdrops",
      v.object({ light: v.string(), dark: v.string() }),
      () => ({ light: this.light.resolved.hex, dark: this.dark.resolved.hex }),
      ({ light, dark }) => {
        this.light.apply(light);
        this.dark.apply(dark);
      },
    );
  }
}

export const backdropStore = new BackdropStore();
