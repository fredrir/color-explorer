import { Slider as SliderPrimitive } from "@base-ui/react/slider";
import type { KeyboardEvent } from "react";

type SliderProps = Pick<
  SliderPrimitive.Root.Props<number>,
  | "value"
  | "min"
  | "max"
  | "step"
  | "largeStep"
  | "onValueChange"
  | "onValueCommitted"
> & {
  label: string;
  readout: string;
  track: string;
  marker?: number | undefined;
  onKeyDown: (event: KeyboardEvent) => void;
};

export function Slider({
  label,
  readout,
  track,
  marker,
  onKeyDown,
  ...props
}: SliderProps) {
  return (
    <SliderPrimitive.Root {...props}>
      <div className="flex items-baseline justify-between">
        <span>{label}</span>
        <span className="font-mono text-xs text-label-secondary tabular-nums">
          {readout}
        </span>
      </div>
      <SliderPrimitive.Control className="flex h-6 touch-none items-center px-2">
        <SliderPrimitive.Track
          className="h-2 w-full before:absolute before:-inset-x-2 before:inset-y-0 before:rounded-full before:bg-track before:shadow-edge"
          style={{ "--track": track }}
        >
          {marker !== undefined && (
            <span
              aria-hidden
              className="absolute inset-y-0 w-0.5 -translate-x-1/2 bg-swatch-ink"
              style={{ left: `${marker * 100}%` }}
            />
          )}
          <SliderPrimitive.Thumb
            aria-label={label}
            aria-valuetext={readout}
            onKeyDown={onKeyDown}
            className="size-4 rounded-full bg-swatch shadow-thumb outline-offset-3 outline-focus has-focus-visible:outline-3"
          />
        </SliderPrimitive.Track>
      </SliderPrimitive.Control>
    </SliderPrimitive.Root>
  );
}
