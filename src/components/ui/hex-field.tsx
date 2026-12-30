import { Input } from "@base-ui/react/input";
import { clipboardHex } from "@lib/clipboard-hex";
import { cn } from "@lib/utils";
import type { ClipboardEvent, ComponentProps, MouseEvent } from "react";

function selectAllOnFirstClick(event: MouseEvent<HTMLInputElement>) {
  if (document.activeElement === event.currentTarget) return;
  event.preventDefault();
  event.currentTarget.focus();
  event.currentTarget.select();
}

function copyHex(event: ClipboardEvent<HTMLInputElement>) {
  const { value, selectionStart, selectionEnd } = event.currentTarget;
  const selected = value.slice(selectionStart ?? 0, selectionEnd ?? 0);
  if (!selected) return;
  event.preventDefault();
  event.clipboardData.setData("text/plain", clipboardHex(selected));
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
      onCopy={copyHex}
      className={cn(
        "w-full min-w-0 cursor-text rounded-tile font-mono text-readout font-medium transition-colors select-text hover:bg-fill focus:bg-fill focus-visible:outline-2 aria-invalid:text-danger",
        className,
      )}
      {...props}
    />
  );
}
