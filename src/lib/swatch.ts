import { resolve, type Oklch, type Swatch } from "@api/engine";
import type { CSSProperties } from "react";

export function swatchStyle(hex: string, ink: string): CSSProperties {
  return { "--swatch": hex, "--swatch-ink": ink };
}

export function toSwatch({ l, c, h }: Oklch): Swatch {
  const { hex, ink } = resolve({ l, c, h });
  return { l, c, h, hex, ink };
}
