import { SegmentedControl } from "@components/ui/segmented-control";
import { views } from "@components/views/registry";
import { uiStore, viewIds } from "@lib/stores/ui-store";
import { observer } from "mobx-react";

const segments = viewIds.map((id) => ({ value: id, label: views[id].label }));

export const ViewSwitcher = observer(function ViewSwitcher() {
  return (
    <SegmentedControl
      aria-label="View"
      material="glass"
      segments={segments}
      value={uiStore.view}
      onValueChange={(id) => uiStore.setView(id)}
    />
  );
});
