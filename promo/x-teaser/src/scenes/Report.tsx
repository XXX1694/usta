import { interpolate, useCurrentFrame } from "remotion";
import { viewAt, type Shot } from "../camera";
import { color, settle } from "../look";
import { AppWindow, Only } from "../parts/AppWindow";
import { Words } from "../parts/Words";
import { beat, CUTS } from "../time";

const FOUND = { x: 286, y: 194, width: 440, height: 372 };
const MISSING = { x: 645, y: 267, width: 46, height: 18 };
const LONG = beat(CUTS.home - CUTS.report);

const SHOTS: Shot[] = [
  { at: 0, x: 520, y: 380, zoom: 2.3, left: 1330, top: 540 },
  { at: LONG, x: 520, y: 380, zoom: 2.44, left: 1330, top: 540, ease: (share) => share },
];

const hold = { extrapolateLeft: "clamp", extrapolateRight: "clamp" } as const;

export const Report = () => {
  const frame = useCurrentFrame();
  const enter = interpolate(frame, [0, 12], [0, 1], { easing: settle, ...hold });
  const leave = interpolate(frame, [LONG - 12, LONG], [1, 0], hold);
  const ring = interpolate(frame, [22, 50], [0, 1], { easing: settle, ...hold });
  return (
    <div style={{ position: "absolute", inset: 0, opacity: leave }}>
      <div style={{ position: "absolute", inset: 0, opacity: enter }}>
        <AppWindow film="d-board" view={viewAt(SHOTS, frame)} from={690}>
          <Only pane={FOUND} />
          <div
            style={{
              position: "absolute",
              left: MISSING.x - (1 - ring) * 16,
              top: MISSING.y - (1 - ring) * 16,
              width: MISSING.width + (1 - ring) * 32,
              height: MISSING.height + (1 - ring) * 32,
              borderRadius: 12,
              border: "1.6px dashed #c4283a",
              boxSizing: "border-box",
              opacity: ring,
            }}
          />
        </AppWindow>
      </div>
      <div style={{ position: "absolute", left: 130, top: 372, width: 640 }}>
        <Words text="Large text hid a button." at={2} size={92} />
        <Words text="Usta caught it." at={beat(2.6)} size={92} tint={color.agent} style={{ marginTop: 14 }} />
      </div>
    </div>
  );
};
