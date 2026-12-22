import type { ScaleStep } from "@api/engine";

export function scaleToCss(steps: readonly ScaleStep[]): string {
  return steps.map(({ step, hex }) => `--color-${step}: ${hex};`).join("\n");
}
