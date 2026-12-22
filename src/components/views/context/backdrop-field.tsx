import { HexField } from "@components/ui/hex-field";
import { observer } from "mobx-react";
import type { KeyboardEvent } from "react";

import type { Backdrop } from "./backdrop-store";

type BackdropFieldProps = { label: string; backdrop: Backdrop };

export const BackdropField = observer(function BackdropField({
  label,
  backdrop,
}: BackdropFieldProps) {
  function finishOnKey(event: KeyboardEvent<HTMLInputElement>) {
    if (event.key === "Escape") backdrop.cancelEdit();
    if (event.key === "Escape" || event.key === "Enter") {
      event.currentTarget.blur();
    }
  }

  return (
    <HexField
      ref={backdrop.commitOnUnmount}
      aria-label={`${label} hex`}
      value={backdrop.draft ?? backdrop.resolved.hex}
      onValueChange={(input) => backdrop.edit(input)}
      onFocus={() => backdrop.beginEdit()}
      onBlur={() => backdrop.commitEdit()}
      onKeyDown={finishOnKey}
      className="-mx-2 h-7 w-20 rounded-control px-2 text-xs font-normal opacity-60 outline-current/40 selection:bg-current/25 hover:bg-current/10 hover:opacity-100 focus:w-44 focus:bg-current/10 focus:opacity-100"
    />
  );
});
