import { parse } from "@api/engine";
import { isShorthandHex } from "@lib/shorthand-hex";
import { action, observable } from "mobx";

import { colorStore } from "./color-store";

const REJECT_DELAY_MS = 500;

class HexDraftStore {
  @observable accessor text: string | null = null;
  @observable accessor invalid = false;
  private rejectTimer: number | undefined;

  @action
  type(text: string) {
    if (this.text === null) colorStore.settle();
    this.clear();
    this.text = text;

    const color = parse(text);
    if (color) {
      // "#181" is usually the start of "#18181b"
      if (!isShorthandHex(text)) colorStore.preview(color);
    } else if (text.trim()) {
      this.rejectTimer = window.setTimeout(
        () => this.reject(),
        REJECT_DELAY_MS,
      );
    }
  }

  @action
  paste(text: string) {
    this.type(text);
    if (parse(text)) this.finish();
  }

  @action
  submit(): boolean {
    if (this.text !== null && !parse(this.text)) {
      this.reject();
      return false;
    }
    this.finish();
    return true;
  }

  @action
  finish() {
    if (this.text === null) return;
    const color = parse(this.text);
    if (color) colorStore.preview(color);
    else colorStore.revert();
    colorStore.settle();
    this.clear();
  }

  @action
  cancel() {
    if (this.text === null) return;
    colorStore.revert();
    this.clear();
  }

  @action
  private reject() {
    this.invalid = true;
  }

  private clear() {
    window.clearTimeout(this.rejectTimer);
    this.text = null;
    this.invalid = false;
  }
}

export const hexDraftStore = new HexDraftStore();
