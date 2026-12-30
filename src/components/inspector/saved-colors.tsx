import { ColorTile } from "@components/ui/color-tile";
import { SectionHeader } from "@components/ui/section-header";
import { Separator } from "@components/ui/separator";
import { savedStore } from "@lib/stores/saved-store";
import { swatchHandlers } from "@lib/swatch-actions";
import { observer } from "mobx-react";

export const SavedColors = observer(function SavedColors() {
  const { swatches, active } = savedStore;
  if (swatches.length === 0) return null;

  return (
    <section className="flex min-h-0 flex-1 flex-col">
      <Separator className="mx-inspector-inset" />
      <SectionHeader className="px-inspector-inset pt-3">Saved</SectionHeader>
      <div className="grid grid-cols-6 content-start gap-2 overflow-y-auto px-inspector-inset pt-2 pb-3">
        {swatches.map((swatch) => (
          <ColorTile
            key={swatch.hex}
            hex={swatch.hex}
            ink={swatch.ink}
            selected={swatch === active}
            {...swatchHandlers(swatch)}
          />
        ))}
      </div>
    </section>
  );
});
