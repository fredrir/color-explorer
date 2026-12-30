import { views } from "@components/views/registry";
import { uiStore } from "@lib/stores/ui-store";
import { cn } from "@lib/utils";
import { observer } from "mobx-react";

export const Stage = observer(function Stage() {
  const { layout, Component } = views[uiStore.view];

  return (
    <main
      data-layout={layout}
      className="relative min-w-0 flex-1 overflow-hidden border-r border-separator bg-window compact:border-r-0"
    >
      <div
        key={uiStore.view}
        className={cn(
          "absolute inset-0",
          layout === "padded" && "top-toolbar overflow-y-auto p-stage-inset",
        )}
      >
        <Component />
      </div>
    </main>
  );
});
