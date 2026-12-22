import type { Role } from "@api/engine";
import { Toggle } from "@base-ui/react/toggle";
import {
  SegmentedControl,
  type Segment,
} from "@components/ui/segmented-control";
import { observer } from "mobx-react";

import { samplesStore, type Category } from "./samples-store";

const categorySegments: readonly Segment<Category>[] = [
  { value: "writing", label: "Writing" },
  { value: "ui", label: "App UI" },
  { value: "code", label: "Code" },
];

const roleSegments: readonly Segment<Role>[] = [
  { value: "background", label: "Background" },
  { value: "text", label: "Text" },
  { value: "accent", label: "Accent" },
];

export const SamplesControls = observer(function SamplesControls() {
  return (
    <div className="flex flex-wrap items-center justify-between gap-2">
      <SegmentedControl
        aria-label="Category"
        segments={categorySegments}
        value={samplesStore.category}
        onValueChange={(category) => samplesStore.setCategory(category)}
      />
      <div className="flex gap-2">
        <div className="h-9 rounded-full bg-fill p-1">
          <Toggle
            pressed={samplesStore.isRoleAutomatic}
            onPressedChange={(pressed) =>
              samplesStore.setRoleAutomatic(pressed)
            }
            className="h-full rounded-full px-3 font-medium text-label-secondary transition-colors hover:text-label data-pressed:bg-knob data-pressed:text-label data-pressed:shadow-knob"
          >
            Auto
          </Toggle>
        </div>
        <SegmentedControl
          aria-label="Color role"
          segments={roleSegments}
          value={samplesStore.role}
          onValueChange={(role) => samplesStore.setRole(role)}
        />
      </div>
    </div>
  );
});
