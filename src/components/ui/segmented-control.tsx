import { Radio } from "@base-ui/react/radio";
import { RadioGroup } from "@base-ui/react/radio-group";
import { cn } from "@lib/utils";
import { cva, type VariantProps } from "class-variance-authority";
import type { MouseEvent } from "react";

const trackVariants = cva("h-9 rounded-full p-1", {
  variants: { material: { fill: "bg-fill", glass: "glass" } },
  defaultVariants: { material: "fill" },
});

const selectionVariants = cva(
  "absolute inset-y-0 left-0 rounded-full transition-transform ease-out",
  {
    variants: {
      material: { fill: "bg-knob shadow-knob", glass: "bg-fill-active" },
    },
    defaultVariants: { material: "fill" },
  },
);

export type Segment<Value extends string> = { value: Value; label: string };

type SegmentedControlProps<Value extends string> = VariantProps<
  typeof trackVariants
> & {
  "aria-label": string;
  segments: readonly Segment<Value>[];
  value: Value;
  onValueChange: (value: Value) => void;
  className?: string;
};

// focus would send the arrow keys to the segments after every click
function keepArrowKeysFree(event: MouseEvent) {
  event.preventDefault();
}

export function SegmentedControl<Value extends string>({
  "aria-label": ariaLabel,
  segments,
  value,
  onValueChange,
  material,
  className,
}: SegmentedControlProps<Value>) {
  const selectedIndex = segments.findIndex(
    (segment) => segment.value === value,
  );

  return (
    <RadioGroup
      aria-label={ariaLabel}
      value={value}
      onValueChange={(next) => onValueChange(next)}
      onMouseDown={keepArrowKeysFree}
      className={cn(trackVariants({ material }), className)}
    >
      <div className="relative grid h-full auto-cols-fr grid-flow-col">
        <span
          aria-hidden
          className={selectionVariants({ material })}
          style={{
            width: `${100 / segments.length}%`,
            transform: `translateX(${selectedIndex * 100}%)`,
          }}
        />
        {segments.map((segment) => (
          <Radio.Root
            key={segment.value}
            value={segment.value}
            className="relative flex items-center justify-center rounded-full px-segment font-medium text-label-secondary transition-colors hover:text-label data-checked:text-label"
          >
            {segment.label}
          </Radio.Root>
        ))}
      </div>
    </RadioGroup>
  );
}
