import { scale } from "@api/engine";
import { clipboardStore } from "@lib/stores/clipboard-store";
import { colorStore } from "@lib/stores/color-store";
import { computed } from "mobx";
import { observer } from "mobx-react";

import { ScaleBand } from "./scale/scale-band";
import { scaleToCss } from "./scale/scale-css";

const scaleSteps = computed(() => scale(colorStore.intent));

export const ScaleView = observer(function ScaleView() {
  const steps = scaleSteps.get();
  const actions = [
    {
      label: "Copy Scale as CSS",
      run: () => void clipboardStore.copy(scaleToCss(steps)),
    },
  ];

  return (
    <div className="flex h-full flex-col">
      {steps.map((step) => (
        <ScaleBand key={step.step} step={step} actions={actions} />
      ))}
    </div>
  );
});
