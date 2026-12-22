import { swatchStyle } from "@lib/swatch";
import { observer } from "mobx-react";

import { BackdropField } from "./backdrop-field";
import type { Backdrop } from "./backdrop-store";
import { Specimens } from "./specimens";

type PaneProps = { label: string; backdrop: Backdrop };

export const Pane = observer(function Pane({ label, backdrop }: PaneProps) {
  const { hex, ink } = backdrop.resolved;

  return (
    <section
      aria-label={label}
      className="@container flex flex-col bg-swatch text-swatch-ink"
      style={swatchStyle(hex, ink)}
    >
      <div className="sticky top-0 z-1 bg-swatch px-5 pt-toolbar pb-2 @xs:px-7 @lg:px-10">
        <BackdropField label={label} backdrop={backdrop} />
      </div>
      <Specimens />
    </section>
  );
});
