import { Separator as SeparatorPrimitive } from "@base-ui/react/separator";
import { cn } from "@lib/utils";

type SeparatorProps = {
  orientation?: "horizontal" | "vertical";
  className?: string;
};

export function Separator({
  orientation = "horizontal",
  className,
}: SeparatorProps) {
  return (
    <SeparatorPrimitive
      orientation={orientation}
      className={cn(
        "shrink-0 bg-separator data-[orientation=horizontal]:h-px data-[orientation=vertical]:w-px",
        className,
      )}
    />
  );
}
