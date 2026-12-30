import type { Swatch } from "@api/engine";
import { swatchStyle } from "@lib/swatch";
import { swatchHandlers } from "@lib/swatch-actions";

type HarmonyFieldProps = {
  swatch: Swatch;
  label: string | undefined;
};

export function HarmonyField({ swatch, label }: HarmonyFieldProps) {
  return (
    <button
      type="button"
      className="flex min-w-0 flex-1 cursor-pointer flex-col items-start justify-end gap-0.5 bg-swatch pr-2 pb-4 pl-stage-inset text-left text-swatch-ink -outline-offset-2 outline-swatch-ink hover:outline-2 focus-visible:outline-3 focus-visible:-outline-offset-3"
      style={swatchStyle(swatch.hex, swatch.ink)}
      {...swatchHandlers(swatch)}
    >
      {label && <span className="font-medium">{label}</span>}
      <span className="font-mono text-xs">{swatch.hex}</span>
    </button>
  );
}
