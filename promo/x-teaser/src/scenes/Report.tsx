import { Img, interpolate, staticFile, useCurrentFrame } from "remotion";
import { viewAt, type Shot } from "../camera";
import { color, glide, settle } from "../look";
import { Face, glassOf, Thickness, type Device } from "../parts/Device";
import { Space } from "../parts/Space";
import { FINE, Stage } from "../parts/Stage";
import { Words } from "../parts/Words";
import { beat, CUTS } from "../time";

const PHONE: Device = { kind: "pixel", x: 541, y: 204, width: 170, height: 352 };
const GLASS = glassOf(PHONE);
const POINT = GLASS.width / 402;
const MISSING = { x: 266, y: 146, width: 98, height: 38 };
const LONG = beat(CUTS.home - CUTS.report);

const even = (share: number) => share;
const hold = { extrapolateLeft: "clamp", extrapolateRight: "clamp" } as const;

const SHOTS: Shot[] = [
  { at: 0, x: 626, y: 380, zoom: 2.4956, left: 560, top: 540 },
  { at: LONG, x: 626, y: 380, zoom: 2.6, left: 560, top: 540, ease: even },
];

export const Report = () => {
  const frame = useCurrentFrame();
  const ring = interpolate(frame, [8, 34], [0, 1], { easing: settle, ...hold });
  const turn = interpolate(frame, [0, beat(2.4), LONG], [0, 24, 14], { easing: glide, ...hold });
  const pulse = interpolate(frame, [beat(2.6), beat(2.6) + 6, beat(2.6) + 30], [0, 1, 0], hold);
  const view = viewAt(SHOTS, frame);
  const wide = (1 - ring) * 22 + pulse * 6;
  return (
    <>
      <Space x={view.left} y={view.top} yaw={turn} pitch={turn * 0.2}>
        <Stage view={view}>
          <Thickness device={PHONE} zoom={view.zoom} />
          <Img
            src={staticFile("still/report.png")}
            style={{ position: "absolute", left: GLASS.x * FINE, top: GLASS.y * FINE, width: GLASS.width * FINE, height: GLASS.height * FINE, borderRadius: GLASS.round * FINE, transform: "translateZ(0.2px)" }}
          />
          <div
            style={{
              position: "absolute",
              left: (GLASS.x + (MISSING.x - wide) * POINT) * FINE,
              top: (GLASS.y + (MISSING.y - wide) * POINT) * FINE,
              width: (MISSING.width + wide * 2) * POINT * FINE,
              height: (MISSING.height + wide * 2) * POINT * FINE,
              borderRadius: 40,
              border: `${1.5 * FINE}px dashed #c4283a`,
              boxSizing: "border-box",
              opacity: ring,
              transform: "translateZ(0.3px)",
            }}
          />
          <Face device={PHONE} glare={0.2 + 0.7 * (frame / LONG)} />
        </Stage>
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
