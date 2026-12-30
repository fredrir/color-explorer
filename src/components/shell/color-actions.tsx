import { Button } from "@components/ui/button";
import { ToolbarGroup } from "@components/ui/toolbar-group";
import { commands } from "@lib/commands";
import { pickerStore } from "@lib/stores/picker-store";
import { savedStore } from "@lib/stores/saved-store";
import { uiStore } from "@lib/stores/ui-store";
import { Bookmark, Pipette, SlidersHorizontal } from "lucide-react";
import { observer } from "mobx-react";

export const ColorActions = observer(function ColorActions() {
  return (
    <ToolbarGroup>
      {pickerStore.supported && (
        <Button
          variant="toolbar"
          aria-label="Pick color"
          title="Pick color"
          onClick={commands.pick}
        >
          <Pipette />
        </Button>
      )}
      <Button
        variant="toolbar"
        aria-label="Save color"
        title="Save color"
        aria-pressed={savedStore.active !== undefined}
        onClick={() => savedStore.toggleActive()}
      >
        <Bookmark />
      </Button>
      <Button
        variant="toolbar"
        aria-label="Inspector"
        title="Inspector"
        aria-controls="inspector"
        aria-expanded={uiStore.inspectorOpen}
        onClick={() => uiStore.toggleInspector()}
        className="hidden aria-expanded:bg-fill-active compact:inline-flex"
      >
        <SlidersHorizontal />
      </Button>
    </ToolbarGroup>
  );
});
