import { interpolate, useCurrentFrame } from "remotion";
import { viewAt, type Shot } from "../camera";
import { glide } from "../look";
import { AppWindow } from "../parts/AppWindow";
import { Words } from "../parts/Words";
import { beat, CUTS } from "../time";

const LONG = beat(CUTS.facts - CUTS.home);

const SHOTS: Shot[] = [
  { at: 0, x: 892, y: 108, zoom: 2.5, left: 960, top: 540 },
  { at: beat(2.6), x: 892, y: 108, zoom: 2.56, left: 960, top: 540, ease: (share) => share },
  { at: beat(5), x: 720, y: 450, zoom: 1.06, left: 960, top: 688, ease: glide },
  { at: LONG, x: 720, y: 450, zoom: 1.07, left: 960, top: 688, ease: (share) => share },
];

const hold = { extrapolateLeft: "clamp", extrapolateRight: "clamp" } as const;

export const Home = () => {
  const frame = useCurrentFrame();
  const enter = interpolate(frame, [0, 24], [0, 1], hold);
  const leave = interpolate(frame, [LONG - 12, LONG], [1, 0], hold);
  const wide = interpolate(frame, [beat(3), beat(5)], [0, 1], hold);
  return (
    <div style={{ position: "absolute", inset: 0, opacity: enter * leave }}>
      <AppWindow film="e-home" view={viewAt(SHOTS, frame)} from={20} framed={wide} />
      <div style={{ position: "absolute", left: 0, right: 0, top: 66, textAlign: "center" }}>
        <Words text="Every agent. Every project. One page." at={beat(4)} size={84} />
      </div>
    </div>
  );
};
