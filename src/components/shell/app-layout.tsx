import { uiStore } from "@lib/stores/ui-store";
import { observer } from "mobx-react";
import type { ReactNode } from "react";

import { Toolbar } from "./toolbar";

type AppLayoutProps = {
  leading?: ReactNode;
  center?: ReactNode;
  trailing?: ReactNode;
  stage: ReactNode;
  inspector: ReactNode;
};

export const AppLayout = observer(function AppLayout({
  leading,
  center,
  trailing,
  stage,
  inspector,
}: AppLayoutProps) {
  return (
    <div className="relative flex h-dvh">
      <Toolbar leading={leading} center={center} trailing={trailing} />
      {stage}
      <aside
        id="inspector"
        aria-label="Inspector"
        data-open={uiStore.inspectorOpen || undefined}
        className="w-inspector shrink-0 bg-sidebar pt-toolbar compact:invisible compact:absolute compact:top-toolbar compact:right-2 compact:z-10 compact:flex compact:max-h-below-toolbar compact:flex-col compact:rounded-xl compact:glass compact:pt-2 compact:opacity-0 compact:transition-reveal compact:data-open:visible compact:data-open:opacity-100"
      >
        {inspector}
      </aside>
    </div>
  );
});
