import { cn } from "@lib/utils";
import type { ComponentProps } from "react";

export function ToolbarGroup({ className, ...props }: ComponentProps<"div">) {
  return (
    <div
      role="group"
      className={cn(
        "flex h-9 items-center gap-0.5 rounded-full glass p-1",
        className,
      )}
      {...props}
    />
  );
}
