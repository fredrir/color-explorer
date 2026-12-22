import { CHROMA_MAX, type Channel } from "@api/engine";
import { Slider } from "@components/ui/slider";
import { nudgeWithArrows } from "@lib/nudge-keys";
import { colorStore } from "@lib/stores/color-store";
import { swatchStyle } from "@lib/swatch";
import { observer } from "mobx-react";

import { channelTrack } from "./channel-track";

type ChannelRange = {
  label: string;
  max: number;
  step: number;
  largeStep: number;
  decimals: number;
};

const ranges: Record<Channel, ChannelRange> = {
  l: { label: "Lightness", max: 1, step: 0.001, largeStep: 0.03, decimals: 3 },
  c: {
    label: "Chroma",
    max: CHROMA_MAX,
    step: 0.001,
    largeStep: 0.02,
    decimals: 3,
  },
  h: { label: "Hue", max: 360, step: 0.1, largeStep: 10, decimals: 1 },
};

const ChannelSlider = observer(function ChannelSlider({
  channel,
}: {
  channel: Channel;
}) {
  const { intent, resolved } = colorStore;
  const { decimals, ...range } = ranges[channel];
  const value = intent[channel];
  const exceedsGamut = channel === "c" && !resolved.inGamut;

  return (
    <Slider
      {...range}
      min={0}
      value={value}
      readout={value.toFixed(decimals)}
      track={channelTrack(intent, channel)}
      marker={exceedsGamut ? resolved.maxChroma / CHROMA_MAX : undefined}
      onValueChange={(next) => colorStore.setChannel(channel, next)}
      onValueCommitted={(_, { reason }) => {
        if (reason === "drag" || reason === "track-press") colorStore.settle();
        else colorStore.settleSoon();
      }}
      onKeyDown={(event) => nudgeWithArrows(event, channel)}
    />
  );
});

export const AdjustSliders = observer(function AdjustSliders() {
  const { hex, ink } = colorStore.resolved;

  return (
    <section className="flex flex-col gap-2.5" style={swatchStyle(hex, ink)}>
      <ChannelSlider channel="l" />
      <ChannelSlider channel="c" />
      <ChannelSlider channel="h" />
    </section>
  );
});
