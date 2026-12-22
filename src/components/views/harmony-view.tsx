import { harmonies, type HarmonyKind } from "@api/engine";
import { colorStore } from "@lib/stores/color-store";
import { computed } from "mobx";
import { observer } from "mobx-react";

import { HarmonyField } from "./harmony/harmony-field";

const labels: Record<HarmonyKind, string> = {
  complementary: "Complementary",
  analogous: "Analogous",
  triadic: "Triadic",
  "split-complementary": "Split-complementary",
};

const harmonySets = computed(() => harmonies(colorStore.intent));

export const HarmonyView = observer(function HarmonyView() {
  return (
    <div className="flex h-full flex-col gap-0.5">
      {harmonySets.get().map(({ kind, swatches }) => (
        <div
          key={kind}
          role="group"
          aria-label={labels[kind]}
          className="flex min-h-0 flex-1"
        >
          {swatches.map((swatch, index) => (
            <HarmonyField
              key={index}
              swatch={swatch}
              label={index === 0 ? labels[kind] : undefined}
            />
          ))}
        </div>
      ))}
    </div>
  );
});
