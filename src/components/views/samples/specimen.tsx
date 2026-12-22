import type { CodeTheme, UiTheme, WritingTheme } from "@api/engine";
import type { ReactNode } from "react";

import { PaletteStrip } from "./palette-strip";
import { themeColors, themeStyle } from "./theme-colors";

type SpecimenProps = {
  theme: WritingTheme | UiTheme | CodeTheme;
  children: ReactNode;
};

export function Specimen({
  theme: { name, ...swatches },
  children,
}: SpecimenProps) {
  const colors = themeColors(swatches);

  return (
    <figure className="flex flex-col gap-2.5">
      <figcaption className="font-semibold">{name}</figcaption>
      <div className="flex flex-col gap-3 @2xl:flex-row">
        <div
          role="img"
          aria-label={`${name} specimen`}
          className="@container relative min-w-0 flex-1 overflow-hidden rounded-xl bg-sample-background after:pointer-events-none after:absolute after:inset-0 after:rounded-xl after:shadow-edge"
          style={themeStyle(colors)}
        >
          {children}
        </div>
        <PaletteStrip name={name} colors={colors} />
      </div>
    </figure>
  );
}
