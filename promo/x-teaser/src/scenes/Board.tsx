import { interpolate, useCurrentFrame } from "remotion";
import { viewAt, type Shot } from "../camera";
import { settle } from "../look";
import { AppWindow, Only } from "../parts/AppWindow";
import { Words } from "../parts/Words";
import { beat, CUTS } from "../time";

const LANES = { x: 505, y: 166, width: 935, height: 388 };
const LONG = beat(CUTS.report - CUTS.board);

const SHOTS: Shot[] = [
  { at: 0, x: 968, y: 360, zoom: 1.96, left: 960, top: 650 },
  { at: LONG, x: 968, y: 360, zoom: 2.04, left: 960, top: 650, ease: (share) => share },
];

const hold = { extrapolateLeft: "clamp", extrapolateRight: "clamp" } as const;

export const Board = () => {
  const frame = useCurrentFrame();
  const enter = interpolate(frame, [0, 36], [0, 1], { easing: settle, ...hold });
  return (
    <>
      <div style={{ position: "absolute", inset: 0, opacity: enter, transform: `translateY(${(1 - enter) * 120}px)` }}>
        <AppWindow film="d-board" view={viewAt(SHOTS, frame)} from={30} rate={1.28}>
          <Only pane={LANES} />
        </AppWindow>
      </div>
      <div style={{ position: "absolute", left: 0, right: 0, top: 92, textAlign: "center" }}>
        <Words text="One test. Every device. Zero tokens." at={6} until={beat(5.2)} size={100} />
        <Words text="Dark mode and large text too." at={beat(5.2)} size={100} />
      </div>
    </>
  );
};
