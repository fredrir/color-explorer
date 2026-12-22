import { Button } from "@components/ui/button";
import { commands } from "@lib/commands";
import { clipboardStore } from "@lib/stores/clipboard-store";
import { colorStore } from "@lib/stores/color-store";
import { Check, Copy } from "lucide-react";
import { observer } from "mobx-react";

import { HexInput } from "./hex-input";

const CopyIcon = observer(function CopyIcon({ text }: { text: string }) {
  return clipboardStore.copiedText === text ? <Check /> : <Copy />;
});

type FormatRowProps = { format: string; value: string; onCopy: () => void };

const FormatRow = observer(function FormatRow({
  format,
  value,
  onCopy,
}: FormatRowProps) {
  return (
    <button
      type="button"
      aria-label={`Copy ${format}`}
      onClick={onCopy}
      className="group flex h-6 cursor-pointer items-center justify-between rounded-control px-2 text-label-secondary transition-colors *:last:size-3.5 hover:bg-fill hover:text-label active:bg-fill-active"
    >
      <span className="font-mono text-xs">{value}</span>
      <span
        data-copied={clipboardStore.copiedText === value || undefined}
        className="opacity-0 transition-opacity *:size-full group-hover:opacity-100 group-focus-visible:opacity-100 data-copied:opacity-100"
      >
        <CopyIcon text={value} />
      </span>
    </button>
  );
});

export const ColorReadout = observer(function ColorReadout() {
  const { hex, rgb, hsl, oklch } = colorStore.resolved.formats;

  return (
    <section className="-mx-2 flex flex-col">
      <div className="mb-1 flex items-center gap-1">
        <HexInput />
        <Button
          variant="icon"
          aria-label="Copy HEX"
          title="Copy"
          onClick={commands["copy-hex"]}
        >
          <CopyIcon text={hex} />
        </Button>
      </div>
      <FormatRow format="RGB" value={rgb} onCopy={commands["copy-rgb"]} />
      <FormatRow format="HSL" value={hsl} onCopy={commands["copy-hsl"]} />
      <FormatRow format="OKLCH" value={oklch} onCopy={commands["copy-oklch"]} />
    </section>
  );
});
