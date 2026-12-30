import type { ReactNode } from "react";

type ToolbarProps = {
  leading?: ReactNode;
  center?: ReactNode;
  trailing?: ReactNode;
};

export function Toolbar({ leading, center, trailing }: ToolbarProps) {
  return (
    <header
      data-tauri-drag-region="deep"
      className="absolute inset-x-0 top-0 z-10 flex h-toolbar items-center"
    >
      <div className="flex-1">
        <div className="flex items-center gap-2 pl-2 macos:pl-traffic-lights">
          {leading}
        </div>
      </div>
      {center}
      <div className="flex-1" />
      <div className="flex w-inspector shrink-0 items-center justify-end gap-2 px-2 compact:w-auto">
        {trailing}
      </div>
    </header>
  );
}
