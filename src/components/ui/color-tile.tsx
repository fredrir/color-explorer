import { swatchStyle } from "@lib/swatch";
import { cn } from "@lib/utils";
import { cva, type VariantProps } from "class-variance-authority";
import type { ComponentProps } from "react";

const colorTileVariants = cva(
  "cursor-pointer overflow-hidden bg-swatch text-swatch-ink",
  {
    variants: {
      size: {
        md: "size-9 rounded-tile shadow-edge outline-offset-2 hover:outline-2 hover:outline-label-tertiary focus-visible:outline-3 aria-pressed:outline-2 aria-pressed:outline-label",
        fill: "flex h-full min-w-0 flex-1 items-end p-3 -outline-offset-2 outline-swatch-ink hover:outline-2 focus-visible:outline-3 aria-pressed:outline-2",
      },
    },
    defaultVariants: { size: "md" },
  },
);

type ColorTileProps = Omit<ComponentProps<"button">, "children" | "style"> &
  VariantProps<typeof colorTileVariants> & {
    hex: string;
    ink: string;
    label?: string;
    selected?: boolean;
  };

export function ColorTile({
  hex,
  ink,
  label,
  selected = false,
  size,
  className,
  ...props
}: ColorTileProps) {
  return (
    <button
      type="button"
      title={hex}
      aria-label={label ? `${label} ${hex}` : hex}
      aria-pressed={selected}
      className={cn(colorTileVariants({ size }), className)}
      style={swatchStyle(hex, ink)}
      {...props}
    >
      {label}
    </button>
  );
}
