import { copyText } from "@api/native";
import { clipboardHex } from "@lib/clipboard-hex";
import { action, observable } from "mobx";

const COPIED_FEEDBACK_MS = 1200;

class ClipboardStore {
  @observable accessor copiedText: string | null = null;
  private resetTimer: number | undefined;

  async copy(text: string) {
    try {
      await copyText(clipboardHex(text));
    } catch (error) {
      console.error("copy failed", error);
      return;
    }
    this.setCopiedText(text);
    window.clearTimeout(this.resetTimer);
    this.resetTimer = window.setTimeout(
      () => this.setCopiedText(null),
      COPIED_FEEDBACK_MS,
    );
  }

  @action
  private setCopiedText(text: string | null) {
    this.copiedText = text;
  }
}

export const clipboardStore = new ClipboardStore();
