import initWasm, {
  chromaMax,
  samples as samplesForRole,
  type Oklch,
  type Role,
  type Samples,
} from "../../crates/color-engine-wasm/pkg/color_engine_wasm";

export {
  fromSrgb,
  harmonies,
  nudge,
  parse,
  ramp,
  resolve,
  scale,
} from "../../crates/color-engine-wasm/pkg/color_engine_wasm";
export type {
  Channel,
  CodeTheme,
  Formats,
  Harmony,
  HarmonyKind,
  Oklch,
  Resolved,
  Role,
  Samples,
  ScaleStep,
  Swatch,
  UiTheme,
  WritingTheme,
} from "../../crates/color-engine-wasm/pkg/color_engine_wasm";

// a live binding: importers see the engine's value once initEngine resolves
export let CHROMA_MAX = 0;

export async function initEngine(): Promise<void> {
  await initWasm();
  CHROMA_MAX = chromaMax();
}

export function samples(color: Oklch, role: Role | "auto"): Samples {
  return samplesForRole(color, role === "auto" ? undefined : role);
}
