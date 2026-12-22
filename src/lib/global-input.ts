import { parse } from "@api/engine";

import { commands } from "./commands";
import { nudgeWithArrows } from "./nudge-keys";
import { colorStore } from "./stores/color-store";
import { hasSelectedText, isTextField } from "./text-field";

export function listenForInput() {
  window.addEventListener("paste", (event) => {
    if (isTextField(document.activeElement)) return;
    const color = parse(event.clipboardData?.getData("text/plain") ?? "");
    if (color) colorStore.activate(color);
  });

  window.addEventListener("copy", (event) => {
    if (hasSelectedText()) return;
    event.preventDefault();
    commands["copy-hex"]();
  });

  // WebKit only enables Copy and Paste outside text fields when these are cancelled
  for (const type of ["beforecopy", "beforepaste"]) {
    window.addEventListener(type, (event) => {
      if (!isTextField(document.activeElement)) event.preventDefault();
    });
  }

  window.addEventListener("keydown", (event) => {
    if (event.defaultPrevented || isTextField(event.target)) return;
    nudgeWithArrows(event);
  });

  // a typed hex has to settle before the press changes the color
  window.addEventListener("pointerdown", ({ target }) => leaveField(target), {
    capture: true,
  });

  window.addEventListener("contextmenu", (event) => {
    if (!isTextField(event.target)) event.preventDefault();
  });
}

function leaveField(target: EventTarget | null) {
  const field = document.activeElement;
  if (!(field instanceof HTMLElement) || !isTextField(field)) return;
  if (target instanceof Node && field.contains(target)) return;
  field.blur();
}
