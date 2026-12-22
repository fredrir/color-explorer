import { HexField } from "@components/ui/hex-field";
import { nudgeWithArrows } from "@lib/nudge-keys";
import { colorStore } from "@lib/stores/color-store";
import { hexDraftStore } from "@lib/stores/hex-draft-store";
import { observer } from "mobx-react";
import type { KeyboardEvent } from "react";

function handleKey(event: KeyboardEvent<HTMLInputElement>) {
  switch (event.key) {
    case "Enter":
      if (hexDraftStore.submit()) event.currentTarget.blur();
      break;
    case "Escape":
      hexDraftStore.cancel();
      event.currentTarget.blur();
      break;
    case "ArrowUp":
    case "ArrowDown":
      hexDraftStore.finish();
      nudgeWithArrows(event);
      break;
  }
}

function isPaste(event: Event): boolean {
  return event instanceof InputEvent && event.inputType === "insertFromPaste";
}

export const HexInput = observer(function HexInput() {
  return (
    <HexField
      value={hexDraftStore.text ?? colorStore.hex}
      aria-invalid={hexDraftStore.invalid}
      onValueChange={(text, { event }) => {
        if (isPaste(event)) hexDraftStore.paste(text);
        else hexDraftStore.type(text);
      }}
      onBlur={() => hexDraftStore.finish()}
      onKeyDown={handleKey}
      className="px-2"
    />
  );
});
