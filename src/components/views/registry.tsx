import type { ViewId } from "@lib/stores/ui-store";
import type { ComponentType } from "react";

import { ContextView } from "./context-view";
import { HarmonyView } from "./harmony-view";
import { SamplesView } from "./samples-view";
import { ScaleView } from "./scale-view";
import { SolidView } from "./solid-view";

export type ViewDefinition = {
  label: string;
  layout: "bleed" | "padded";
  Component: ComponentType;
};

export const views: Record<ViewId, ViewDefinition> = {
  solid: { label: "Solid", layout: "bleed", Component: SolidView },
  context: { label: "Context", layout: "bleed", Component: ContextView },
  scale: { label: "Scale", layout: "bleed", Component: ScaleView },
  harmony: { label: "Harmony", layout: "bleed", Component: HarmonyView },
  samples: { label: "Samples", layout: "bleed", Component: SamplesView },
};
