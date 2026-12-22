import type { ReactNode } from "react";

import { Toolbar } from "./toolbar";

type AppLayoutProps = {
  leading?: ReactNode;
  center?: ReactNode;
  trailing?: ReactNode;
  stage: ReactNode;
  inspector: ReactNode;
};

export function AppLayout({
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
        aria-label="Inspector"
        className="w-inspector shrink-0 bg-sidebar pt-toolbar"
      >
        {inspector}
      </aside>
    </div>
  );
}
