import { observer } from "mobx-react";

import { CodeSpecimen } from "./samples/code-specimen";
import { SamplesControls } from "./samples/samples-controls";
import { samplesStore } from "./samples/samples-store";
import { Specimen } from "./samples/specimen";
import { UiSpecimen } from "./samples/ui-specimen";
import { WritingSpecimen } from "./samples/writing-specimen";

const specimenContent = {
  writing: <WritingSpecimen />,
  ui: <UiSpecimen />,
  code: <CodeSpecimen />,
};

const Specimens = observer(function Specimens() {
  const { category, samples } = samplesStore;

  return samples[category].map((theme, index) => (
    <Specimen key={index} theme={theme}>
      {specimenContent[category]}
    </Specimen>
  ));
});

export const SamplesView = observer(function SamplesView() {
  return (
    <div className="flex h-full flex-col pt-toolbar">
      <div className="px-6 pt-4 pb-5">
        <SamplesControls />
      </div>
      <div
        key={samplesStore.category}
        className="min-h-0 flex-1 overflow-y-auto px-6 pb-6"
      >
        <div className="@container flex flex-col gap-8">
          <Specimens />
        </div>
      </div>
    </div>
  );
});
