import { interpolate, useCurrentFrame } from "remotion";
import { viewAt, type Shot } from "../camera";
import { glide, plunge } from "../look";
import { AppWindow } from "../parts/AppWindow";
import { Space } from "../parts/Space";
import { Words } from "../parts/Words";
import { beat, CUTS } from "../time";

const LONG = beat(CUTS.states - CUTS.home);
const LEAVES = beat(1.4);
const WIDE = beat(3.7);
const DIVES = LONG - 32;

const even = (share: number) => share;
const hold = { extrapolateLeft: "clamp", extrapolateRight: "clamp" } as const;

const SHOTS: Shot[] = [
  { at: 0, x: 892, y: 104, zoom: 2.72, left: 960, top: 540 },
  { at: LEAVES, x: 892, y: 104, zoom: 2.64, left: 960, top: 540, ease: even },
  { at: WIDE, x: 720, y: 450, zoom: 1.12, left: 960, top: 690, ease: glide },
  { at: DIVES, x: 720, y: 450, zoom: 1.15, left: 960, top: 690, ease: even },
  { at: LONG, x: 1231, y: 490, zoom: 8, left: 960, top: 540, ease: plunge },
];

export const Home = () => {
  const frame = useCurrentFrame();
  const view = viewAt(SHOTS, frame);
  const enter = interpolate(frame, [0, 10], [0, 1], hold);
  const wide = interpolate(frame, [LEAVES, WIDE], [0, 1], hold);
  const lean = interpolate(frame, [LEAVES, WIDE, DIVES, LONG], [0, 1, 0.72, 0], { easing: glide, ...hold });
  const near = interpolate(frame, [LONG - 4, LONG], [1, 0.4], hold);
  return (
    <>
      <div style={{ position: "absolute", inset: 0, opacity: enter * near }}>
        <Space x={view.left} y={view.top} pitch={26 * lean} yaw={-13 * lean} roll={4 * lean} reach={2100}>
          <AppWindow film="e-home" view={view} from={20} framed={wide} />
        </Space>
      </div>
      <div style={{ position: "absolute", left: 0, right: 0, top: 70, textAlign: "center" }}>
        <Words text="Every agent. Every project. One page." at={beat(2.9)} until={DIVES + 10} size={96} />
      </div>
    </>
  );
};
