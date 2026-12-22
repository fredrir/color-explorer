import { cn } from "@lib/utils";
import type { ComponentProps } from "react";

export function SectionHeader({ className, ...props }: ComponentProps<"h2">) {
  return (
    <h2
      className={cn(
        "text-caption font-semibold text-label-secondary",
        className,
      )}
      {...props}
    />
  );
}
