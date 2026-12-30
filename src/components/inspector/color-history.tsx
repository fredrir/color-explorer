import { ColorTile } from "@components/ui/color-tile";
import { SectionHeader } from "@components/ui/section-header";
import { Separator } from "@components/ui/separator";
import { colorStore } from "@lib/stores/color-store";
import { HISTORY_LIMIT, historyStore } from "@lib/stores/history-store";
import { swatchHandlers } from "@lib/swatch-actions";
import { observer } from "mobx-react";

export const ColorHistory = observer(function ColorHistory() {
  const { swatches } = historyStore;
  if (swatches.length === 0) return null;

  return (
    <section className="mt-auto flex flex-col gap-2 px-inspector-inset pb-4">
      <Separator className="mb-1" />
      <SectionHeader>Recent</SectionHeader>
      <div
        className="relative flex h-8 after:pointer-events-none after:absolute after:inset-0 after:rounded-tile after:shadow-edge"
        style={{ width: `${(swatches.length / HISTORY_LIMIT) * 100}%` }}
      >
        {swatches.map((swatch) => (
          <ColorTile
            key={swatch.hex}
            size="fill"
            hex={swatch.hex}
            ink={swatch.ink}
            selected={swatch.hex === colorStore.hex}
            className="first:rounded-l-tile last:rounded-r-tile"
            {...swatchHandlers(swatch)}
            onClick={() => colorStore.revisit(swatch)}
          />
        ))}
      </div>
    </section>
  );
});
