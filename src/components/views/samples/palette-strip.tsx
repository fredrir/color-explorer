import { clipboardStore } from "@lib/stores/clipboard-store";
import { colorStore } from "@lib/stores/color-store";
import { observer } from "mobx-react";

import { PaletteChip } from "./palette-chip";
import { samplesStore } from "./samples-store";
import {
  isActiveSlot,
  roleLabel,
  themeCss,
  type ThemeColor,
} from "./theme-colors";

type PaletteStripProps = {
  name: string;
  colors: readonly ThemeColor[];
};

export const PaletteStrip = observer(function PaletteStrip({
  name,
  colors,
}: PaletteStripProps) {
  const copyTheme = {
    label: "Copy Theme as CSS",
    run: () => void clipboardStore.copy(themeCss(colors)),
  };

  return (
    <div
      role="group"
      aria-label={`${name} colors`}
      className="flex flex-wrap gap-2 @2xl:w-40 @2xl:shrink-0 @2xl:flex-col @2xl:flex-nowrap"
    >
      {colors.map(({ role, swatch }) => (
        <PaletteChip
          key={role}
          label={roleLabel(role)}
          swatch={swatch}
          active={isActiveSlot(role, samplesStore.role)}
          actions={[
            { label: "Make Active", run: () => colorStore.activate(swatch) },
            copyTheme,
          ]}
          className={colors.length > 8 ? "basis-1/6" : "basis-1/5"}
        />
      ))}
    </div>
  );
});
