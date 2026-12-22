import { interpolate, useCurrentFrame } from "remotion";
import { project, viewAt, type Shot } from "../camera";
import { color, glide, plunge } from "../look";
import { AppWindow, Only } from "../parts/AppWindow";
import { WritingEagle } from "../parts/Eagle";
import { Words } from "../parts/Words";
import { smooth } from "../logo/state";
import { beat, FPS } from "../time";

const PHONE = { x: 1073, y: 111, width: 254, height: 515, round: 57 };
const MARK = { x: 328, y: 778.3, side: 20 };
const CLOSE = 16.8;

const SHOTS: Shot[] = [
  { at: 0, x: 1200, y: 368, zoom: 1.84, left: 1370, top: 540 },
  { at: beat(8), x: 1200, y: 368, zoom: 1.94, left: 1370, top: 540, ease: (share) => share },
  { at: beat(11.4), x: 720, y: 450, zoom: 1.12, left: 960, top: 540, ease: glide },
  { at: beat(14.2), x: 720, y: 450, zoom: 1.14, left: 960, top: 540, ease: (share) => share },
  { at: beat(16), x: MARK.x, y: MARK.y, zoom: CLOSE, left: 960, top: 540, ease: plunge },
];

export const Phone = () => {
  const frame = useCurrentFrame();
  const view = viewAt(SHOTS, frame);
  const alone = interpolate(frame, [beat(8), beat(10)], [1, 0], { extrapolateLeft: "clamp", extrapolateRight: "clamp" });
  const near = interpolate(view.zoom, [2.6, 7], [0, 1], { extrapolateLeft: "clamp", extrapolateRight: "clamp" });
  const diving = frame > beat(14.2) ? near : 0;
  const spot = project(view, MARK.x, MARK.y);
  return (
    <>
      <div style={{ position: "absolute", inset: 0, opacity: 1 - diving }}>
        <AppWindow film="a-pair" view={view} from={6} framed={1 - alone}>
          {alone > 0 && <Only pane={PHONE} strength={alone} />}
        </AppWindow>
      </div>
      {diving > 0 && <WritingEagle left={spot.left} top={spot.top} side={MARK.side * view.zoom} seconds={frame / FPS} id="dive" strength={diving} merge={smooth((frame - beat(16) + 13) / 12)} />}
      <div style={{ position: "absolute", left: 130, top: 356, whiteSpace: "nowrap" }}>
        <Words text="Nobody is touching" at={-60} until={beat(8.4)} size={106} />
        <Words text="this phone." at={-60} until={beat(8.4)} size={106} />
        <Words text="Two agents are." at={beat(4)} until={beat(8.4)} size={106} tint={color.agent} style={{ marginTop: 22 }} />
      </div>
    </>
  );
};
