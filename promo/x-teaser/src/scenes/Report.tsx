import { interpolate, useCurrentFrame } from "remotion";
import { viewAt, type Shot } from "../camera";
import { color, glide, settle } from "../look";
import { AppWindow } from "../parts/AppWindow";
import { Space } from "../parts/Space";
import { Words } from "../parts/Words";
import { beat, CUTS } from "../time";

const PHONE = { x: 541, y: 204, width: 172, height: 352, round: 25 };
const MISSING = { x: 645, y: 267, width: 46, height: 18 };
const LONG = beat(CUTS.home - CUTS.report);
const BACK = beat(1.3);
const SEEN = beat(3);

const even = (share: number) => share;
const hold = { extrapolateLeft: "clamp", extrapolateRight: "clamp" } as const;

const SHOTS: Shot[] = [
  { at: 0, x: 668, y: 277, zoom: 4.7, left: 700, top: 440 },
  { at: BACK, x: 668, y: 277, zoom: 4.86, left: 700, top: 440, ease: even },
  { at: SEEN, x: 627, y: 380, zoom: 2.5, left: 560, top: 540, ease: glide },
  { at: LONG, x: 627, y: 380, zoom: 2.6, left: 560, top: 540, ease: even },
];

export const Report = () => {
  const frame = useCurrentFrame();
  const ring = interpolate(frame, [6, 30], [0, 1], { easing: settle, ...hold });
  const turn = interpolate(frame, [BACK, SEEN, LONG], [0, 22, 15], hold);
  const view = viewAt(SHOTS, frame);
  return (
    <>
      <Space x={view.left} y={view.top} yaw={turn} pitch={turn * 0.22}>
        <AppWindow film="d-board" view={view} from={690} clip={PHONE} body={PHONE} solid={frame > BACK ? 1 : 0}>
          <div
            style={{
              position: "absolute",
              left: MISSING.x - (1 - ring) * 14,
              top: MISSING.y - (1 - ring) * 14,
              width: MISSING.width + (1 - ring) * 28,
              height: MISSING.height + (1 - ring) * 28,
              borderRadius: 12,
              border: "1.5px dashed #c4283a",
              boxSizing: "border-box",
              opacity: ring,
            }}
          />
        </AppWindow>
      </Space>
      <div style={{ position: "absolute", left: 990, top: 350, whiteSpace: "nowrap" }}>
        <Words text="Large text" at={8} size={118} />
        <Words text="hid a button." at={12} size={118} />
        <Words text="Usta caught it." at={beat(2.6)} size={118} tint={color.agent} style={{ marginTop: 24 }} />
      </div>
      <div style={{ position: "absolute", left: 996, top: 790 }}>
        <Words text="Pixel 9 Pro, dark mode, step 5" at={beat(3.2)} size={40} weight={450} tint={color.quiet} step={2} />
      </div>
    </>
  );
};
