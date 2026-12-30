import { createCn } from "cn/config";

export const cn = createCn({
  extend: {
    theme: {
      text: ["caption", "body", "readout"],
      radius: ["control", "tile"],
      shadow: ["glass", "knob", "edge", "thumb"],
      spacing: [
        "toolbar",
        "inspector",
        "inspector-inset",
        "stage-inset",
        "segment",
        "traffic-lights",
      ],
    },
  },
});
