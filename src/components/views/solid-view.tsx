import { colorStore } from "@lib/stores/color-store";
import { swatchStyle } from "@lib/swatch";
import { swatchHandlers } from "@lib/swatch-actions";
import { observer } from "mobx-react";

export const SolidView = observer(function SolidView() {
  const { intent, resolved } = colorStore;
  const { onContextMenu } = swatchHandlers({ ...resolved, ...intent });

  return (
    <div
      className="h-full bg-swatch"
      style={swatchStyle(resolved.hex, resolved.ink)}
      onContextMenu={onContextMenu}
    />
  );
});
