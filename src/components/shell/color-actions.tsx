import { Button } from "@components/ui/button";
import { ToolbarGroup } from "@components/ui/toolbar-group";
import { commands } from "@lib/commands";
import { pickerStore } from "@lib/stores/picker-store";
import { savedStore } from "@lib/stores/saved-store";
import { Bookmark, Pipette } from "lucide-react";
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
    </ToolbarGroup>
  );
});
