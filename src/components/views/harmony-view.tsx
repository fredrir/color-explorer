import type { HarmonyKind } from "@api/engine";
import { harmonyStore } from "@lib/stores/harmony-store";
import { observer } from "mobx-react";

import { HarmonyField } from "./harmony/harmony-field";

const labels: Record<HarmonyKind, string> = {
  complementary: "Complementary",
  analogous: "Analogous",
  triadic: "Triadic",
  "split-complementary": "Split-complementary",
};

export const HarmonyView = observer(function HarmonyView() {
  return (
    <div className="flex h-full flex-col gap-0.5">
      {harmonyStore.sets.map(({ kind, swatches }) => (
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
