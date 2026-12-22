import { colorStore } from "@lib/stores/color-store";
import { swatchStyle } from "@lib/swatch";
import { observer } from "mobx-react";

const folders = [
  { name: "Photos", size: "12.4 GB" },
  { name: "Music", size: "3.1 GB" },
  { name: "Documents", size: "860 MB" },
];

export const Specimens = observer(function Specimens() {
  const { hex, ink } = colorStore.resolved;

  return (
    <div className="flex flex-auto flex-col" style={swatchStyle(hex, ink)}>
      <div className="flex flex-auto flex-col gap-8 px-5 pb-8 @xs:px-7 @lg:px-10">
        <BorderSpecimen />
        <TextSpecimen />
        <FillSpecimen />
      </div>
      <SurfaceSpecimen />
    </div>
  );
});

function BorderSpecimen() {
  return (
    <section aria-label="Border" className="flex flex-1 flex-col gap-3">
      <div className="flex flex-1 flex-col rounded-xl border border-swatch">
        <div className="flex items-baseline justify-between border-b border-swatch px-5 py-4">
          <span className="text-base font-semibold">Storage</span>
          <span className="tabular-nums opacity-60">16.4 GB</span>
        </div>
        <div className="flex flex-1 flex-col divide-y-context-hairline divide-swatch px-5">
          {folders.map(({ name, size }) => (
            <div
              key={name}
              className="flex min-h-12 flex-1 items-center justify-between"
            >
              <span>{name}</span>
              <span className="tabular-nums opacity-60">{size}</span>
            </div>
          ))}
        </div>
      </div>
      <div className="flex gap-3">
        <div className="flex h-9 min-w-0 flex-1 items-center rounded-tile border border-swatch px-3">
          <span className="opacity-60">Search</span>
        </div>
        <div className="flex h-9 items-center rounded-tile border-2 border-swatch px-4 font-medium">
          Share
        </div>
      </div>
    </section>
  );
}

function TextSpecimen() {
  return (
    <section aria-label="Text" className="flex flex-col gap-1 text-swatch">
      <span className="text-3xl font-semibold tracking-tight @lg:text-5xl">
        Shared files
      </span>
      <span className="text-base">Three folders changed today</span>
      <span className="text-caption font-medium">Synced 4 minutes ago</span>
    </section>
  );
}

function FillSpecimen() {
  return (
    <section aria-label="Fill" className="flex items-center gap-3">
      <span className="flex h-9 items-center rounded-tile bg-swatch px-4 font-medium text-swatch-ink">
        Upload
      </span>
      <span className="flex h-6 items-center rounded-full bg-swatch px-2.5 text-caption font-semibold text-swatch-ink">
        New
      </span>
    </section>
  );
}

function SurfaceSpecimen() {
  return (
    <section
      aria-label="Surface"
      className="flex flex-auto flex-col justify-center gap-1 bg-swatch px-5 py-7 text-swatch-ink @xs:px-7 @lg:px-10"
    >
      <span className="text-base font-semibold">Backup complete</span>
      <span className="opacity-70">All 214 files are safe</span>
    </section>
  );
}
