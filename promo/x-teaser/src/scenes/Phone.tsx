import { interpolate, useCurrentFrame } from "remotion";
import { project, viewAt, type Shot } from "../camera";
import { smooth } from "../logo/state";
import { color, glide, plunge } from "../look";
import { AppWindow, unfold, WHOLE } from "../parts/AppWindow";
import { Face, glassOf, Thickness, type Device } from "../parts/Device";
import { WritingEagle } from "../parts/Eagle";
import { Space } from "../parts/Space";
import { Words } from "../parts/Words";
import { beat, FPS } from "../time";

const PHONE: Device = { kind: "iphone", x: 1077.5, y: 114, width: 244.5, height: 508.5 };
const MARK = { x: 328, y: 778.3, side: 20 };
const CLOSE = 16.8;
const OPENS = beat(6.4);
const OPEN = beat(8.6);
const DIVES = beat(10.4);
const LONG = beat(12);

const even = (share: number) => share;
const hold = { extrapolateLeft: "clamp", extrapolateRight: "clamp" } as const;

const SHOTS: Shot[] = [
  { at: 0, x: 1200, y: 368, zoom: 1.84, left: 1420, top: 540 },
  { at: OPENS, x: 1200, y: 368, zoom: 1.76, left: 1400, top: 540, ease: even },
  { at: OPEN, x: 720, y: 450, zoom: 1.13, left: 960, top: 540, ease: glide },
  { at: DIVES, x: 720, y: 450, zoom: 1.155, left: 960, top: 540, ease: even },
  { at: LONG, x: MARK.x, y: MARK.y, zoom: CLOSE, left: 960, top: 540, ease: plunge },
];

export const Phone = () => {
  const frame = useCurrentFrame();
  const view = viewAt(SHOTS, frame);
  const open = interpolate(frame, [OPENS, OPEN], [0, 1], { easing: glide, ...hold });
  const orbit = interpolate(frame, [0, OPENS], [0, 1], hold);
  const leaves = interpolate(frame, [OPENS + 2, OPENS + 18], [0, 1], hold);
  const near = frame > DIVES ? interpolate(view.zoom, [2.6, 7], [0, 1], hold) : 0;
  const spot = project(view, MARK.x, MARK.y);
  return (
    <>
      <Space x={view.left} y={view.top} yaw={(-34 + 16 * orbit) * (1 - open)} pitch={(11 - 5 * orbit) * (1 - open)} roll={(3 - 2 * orbit) * (1 - open)}>
        <div style={{ position: "absolute", inset: 0, transformStyle: "preserve-3d", opacity: near > 0 ? 1 - near : undefined }}>
          <AppWindow
            film="a-pair"
            view={view}
            from={6}
            framed={open}
            clips={[unfold(glassOf(PHONE), WHOLE, open)]}
            behind={<Thickness device={PHONE} zoom={view.zoom} strength={1 - leaves} />}
          >
            <Face device={PHONE} strength={1 - leaves} glare={orbit} />
          </AppWindow>
        </div>
      </Space>
      {near > 0 && <WritingEagle left={spot.left} top={spot.top} side={MARK.side * view.zoom} seconds={frame / FPS} id="dive" strength={near} merge={smooth((frame - LONG + 13) / 12)} />}
      <div style={{ position: "absolute", left: 120, top: 340, whiteSpace: "nowrap" }}>
        <Words text="Nobody is touching" at={-60} until={OPENS + 6} size={112} />
        <Words text="this phone." at={-60} until={OPENS + 8} size={112} />
        <Words text="Two agents are." at={beat(2.75)} until={OPENS + 10} size={112} tint={color.agent} style={{ marginTop: 26 }} />
      </div>
    </>
  );
};
