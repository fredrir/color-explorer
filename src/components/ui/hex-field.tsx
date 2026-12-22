import { Input } from "@base-ui/react/input";
import { cn } from "@lib/utils";
import type { ComponentProps, MouseEvent } from "react";

function selectAllOnFirstClick(event: MouseEvent<HTMLInputElement>) {
  if (document.activeElement === event.currentTarget) return;
  event.preventDefault();
  event.currentTarget.focus();
  event.currentTarget.select();
}

type HexFieldProps = Omit<ComponentProps<typeof Input>, "className"> & {
  className?: string;
};

export function HexField({ className, ...props }: HexFieldProps) {
  return (
    <Input
      aria-label="Hex"
      autoCapitalize="off"
      autoComplete="off"
      autoCorrect="off"
      spellCheck={false}
      onMouseDown={selectAllOnFirstClick}
      className={cn(
        "w-full min-w-0 cursor-text rounded-tile font-mono text-readout font-medium transition-colors select-text hover:bg-fill focus:bg-fill focus-visible:outline-2 aria-invalid:text-danger",
        className,
      )}
      {...props}
    />
  );
}
