import { interpolate, useCurrentFrame } from "remotion";
import { viewAt, type Shot } from "../camera";
import { glide, plunge } from "../look";
import { AppWindow } from "../parts/AppWindow";
import { Space } from "../parts/Space";
import { Words } from "../parts/Words";
import { beat, CUTS } from "../time";

const LANES = { x: 505, y: 166, width: 935, height: 388, round: 0 };
const LONG = beat(CUTS.report - CUTS.board);
const WIDE = 112;
const DIVES = LONG - 34;

const even = (share: number) => share;
const hold = { extrapolateLeft: "clamp", extrapolateRight: "clamp" } as const;

const SHOTS: Shot[] = [
  { at: 0, x: 600, y: 362, zoom: 3.22, left: 960, top: 540 },
  { at: 14, x: 604, y: 362, zoom: 3.16, left: 960, top: 540, ease: even },
  { at: WIDE, x: 968, y: 360, zoom: 1.94, left: 960, top: 648, ease: glide },
  { at: DIVES, x: 968, y: 360, zoom: 2.02, left: 960, top: 648, ease: even },
  { at: LONG, x: 1068, y: 279, zoom: 6.5, left: 700, top: 440, ease: plunge },
];

export const Board = () => {
  const frame = useCurrentFrame();
  const yaw = interpolate(frame, [0, 14, 62, WIDE + 30, LONG], [-6, -8, -40, -7, 0], { easing: (share) => share * share * (3 - 2 * share), ...hold });
  const pitch = interpolate(frame, [0, 62, WIDE + 30, LONG], [2, 9, 3, 0], hold);
  return (
    <>
      <Space yaw={yaw} pitch={pitch} reach={2000}>
        <AppWindow film="d-board" view={viewAt(SHOTS, frame)} from={30} rate={1.28} clip={LANES} />
      </Space>
      <div style={{ position: "absolute", left: 0, right: 0, top: 84, textAlign: "center" }}>
        <Words text="One test. Every device. Zero tokens." at={WIDE - 34} until={beat(6.3)} size={104} />
        <Words text="Dark mode and large text too." at={beat(6.3)} until={DIVES + 12} size={104} />
      </div>
    </>
  );
};
