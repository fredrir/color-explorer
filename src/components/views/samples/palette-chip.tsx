import type { Swatch } from "@api/engine";
import { clipboardStore } from "@lib/stores/clipboard-store";
import { swatchStyle } from "@lib/swatch";
import { swatchHandlers, type SwatchAction } from "@lib/swatch-actions";
import { cn } from "@lib/utils";
import { Check } from "lucide-react";
import { observer } from "mobx-react";

type PaletteChipProps = {
  label: string;
  swatch: Swatch;
  active: boolean;
  actions: readonly SwatchAction[];
  className: string;
};

export const PaletteChip = observer(function PaletteChip({
  label,
  swatch,
  active,
  actions,
  className,
}: PaletteChipProps) {
  const { hex, ink } = swatch;

  return (
    <button
      type="button"
      aria-label={`Copy ${label} ${hex}`}
      aria-current={active}
      className={cn(
        "flex h-11 min-w-0 grow cursor-pointer flex-col justify-center rounded-tile bg-swatch px-2 text-left text-caption whitespace-nowrap text-swatch-ink shadow-edge outline-offset-2 focus-visible:outline-3 @2xl:h-auto @2xl:basis-0 @2xl:flex-row @2xl:items-center @2xl:justify-between @2xl:px-3",
        active
          ? "outline-2 outline-label"
          : "hover:outline-2 hover:outline-label-tertiary",
        className,
      )}
      style={swatchStyle(hex, ink)}
      onClick={() => void clipboardStore.copy(hex)}
      onContextMenu={swatchHandlers(swatch, actions).onContextMenu}
    >
      <span className="font-medium">{label}</span>
      {clipboardStore.copiedText === hex ? (
        <Check className="size-3.5 stroke-3" />
      ) : (
        <span className="font-mono">{hex}</span>
      )}
    </button>
  );
});
