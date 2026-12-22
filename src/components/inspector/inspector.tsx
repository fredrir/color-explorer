import { AdjustSliders } from "./adjust-sliders";
import { ColorHistory } from "./color-history";
import { ColorReadout } from "./color-readout";
import { SavedColors } from "./saved-colors";

export function Inspector() {
  return (
    <div className="flex h-full flex-col">
      <div className="flex flex-col gap-4 px-4 pt-2 pb-3">
        <ColorReadout />
        <AdjustSliders />
      </div>
      <SavedColors />
      <ColorHistory />
    </div>
  );
}
