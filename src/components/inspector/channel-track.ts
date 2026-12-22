import { ramp, type Channel, type Oklch } from "@api/engine";

const STOPS: Record<Channel, number> = { l: 17, c: 17, h: 37 };

export function channelTrack(color: Oklch, channel: Channel): string {
  const stops = ramp(
    channel === "h" ? withVisibleHue(color) : color,
    channel,
    STOPS[channel],
  );
  // the thumb center stops half a thumb short of both track ends
  const first = `${stops.at(0)} 0.5rem`;
  const last = `${stops.at(-1)} calc(100% - 0.5rem)`;
  return `linear-gradient(to right, ${[first, ...stops.slice(1, -1), last].join()})`;
}

function withVisibleHue({ l, c, h }: Oklch): Oklch {
  return { l: Math.min(Math.max(l, 0.45), 0.85), c: Math.max(c, 0.1), h };
}
