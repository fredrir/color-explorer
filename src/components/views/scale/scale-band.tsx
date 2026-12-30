import type { ScaleStep } from "@api/engine";
import { swatchStyle } from "@lib/swatch";
import { swatchHandlers, type SwatchAction } from "@lib/swatch-actions";
import { cn } from "@lib/utils";

type ScaleBandProps = {
  step: ScaleStep;
  actions: readonly SwatchAction[];
};

export function ScaleBand({ step, actions }: ScaleBandProps) {
  return (
    <button
      type="button"
      aria-pressed={step.base}
      className={cn(
        "flex min-h-0 items-center bg-swatch px-stage-inset text-swatch-ink -outline-offset-2 outline-swatch-ink first:pt-toolbar focus-visible:outline-3 focus-visible:-outline-offset-3",
        step.base ? "flex-3" : "flex-1 cursor-pointer hover:outline-2",
      )}
      style={swatchStyle(step.hex, step.ink)}
      {...swatchHandlers(step, actions)}
    >
      <span className="w-12 text-left font-medium tabular-nums">
        {step.step}
      </span>
      <span className="font-mono text-xs">{step.hex}</span>
    </button>
  );
}
