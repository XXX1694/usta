import { interpolate, useCurrentFrame } from "remotion";
import { project, viewAt, type Shot } from "../camera";
import { smooth } from "../logo/state";
import { color, glide, settle } from "../look";
import { AppWindow } from "../parts/AppWindow";
import { Face, glassOf, Thickness, type Device } from "../parts/Device";
import { COVERS, Dot } from "../parts/Dot";
import { Space } from "../parts/Space";
import { Words } from "../parts/Words";
import { beat, CUTS } from "../time";

const BAR = { x: 972, y: 629, width: 456, height: 30, round: 0 };
const PHONE: Device = { kind: "iphone", x: 1077.5, y: 114, width: 244.5, height: 508.5 };
const FROM = 50;
const PRESS = 108 - FROM;
const RELEASE = 144 - FROM;
const LONG = beat(CUTS.board - CUTS.touch);
const LANDS = 22;
const FINGER = 29;

const hold = { extrapolateLeft: "clamp", extrapolateRight: "clamp" } as const;

const SHOTS: Shot[] = [
  { at: 0, x: 1200, y: 376, zoom: 1.72, left: 960, top: 530 },
  { at: LONG, x: 1200, y: 376, zoom: 1.82, left: 960, top: 530, ease: (share) => share },
];

export const Touch = () => {
  const frame = useCurrentFrame();
  const view = viewAt(SHOTS, frame);
  const reach = interpolate(frame, [LANDS - 6, PRESS - 4], [0, 1], { easing: glide, ...hold });
  const drag = smooth((frame - PRESS) / (RELEASE - PRESS));
  const press = smooth((frame - PRESS + 5) / 5) * (1 - smooth((frame - RELEASE) / 8));
  const shrink = interpolate(frame, [0, LANDS], [1, 0], { easing: (share) => 1 - (1 - share) ** 3, ...hold });
  const lift = smooth((frame - RELEASE - 4) / 20);
  const ring = interpolate(frame, [PRESS, PRESS + 26], [0, 1], { easing: settle, ...hold });
  const hand = project(view, 1356 - 126 * reach - 4 * drag, 640 - 140 * reach - 190 * drag);
  const orbit = frame / LONG;
  const held = interpolate(frame, [PRESS, PRESS + 8], [0, 1], hold);
  return (
    <>
      <Space yaw={20 - 26 * orbit} pitch={7 - 5 * orbit} depth={-26 * press}>
        <AppWindow film="c-take" view={view} from={FROM} clips={[glassOf(PHONE), BAR]} behind={<Thickness device={PHONE} zoom={view.zoom} />}>
          <Face device={PHONE} held={held} glare={0.25 + 0.6 * orbit} />
        </AppWindow>
        {frame >= PRESS && <Dot left={hand.left} top={hand.top} radius={FINGER + 70 * ring} strength={0.4 * (1 - ring)} />}
        <div style={{ position: "absolute", inset: 0, transform: "translateZ(24px)" }}>
          <Dot left={hand.left} top={hand.top} radius={FINGER * (1 - 0.2 * press) * (1 + 0.5 * lift) + COVERS * shrink ** 1.5} strength={(shrink > 0 ? 1 : 0.94) * (1 - lift)} />
        </div>
      </Space>
      <div style={{ position: "absolute", left: 96, top: 396, whiteSpace: "nowrap" }}>
        <Words text="Touch" at={12} size={118} />
        <Words text="the screen." at={16} size={118} />
      </div>
      <div style={{ position: "absolute", left: 1322, top: 396, whiteSpace: "nowrap" }}>
        <Words text="The agent" at={PRESS + 10} size={118} tint={color.agent} />
        <Words text="waits." at={PRESS + 14} size={118} tint={color.agent} />
      </div>
      <div style={{ position: "absolute", left: 1326, top: 690, width: 520 }}>
        <Words text="Live iOS and Android, right inside the IDE." at={PRESS + 58} size={40} weight={450} tint={color.quiet} step={2} style={{ lineHeight: 1.3 }} />
      </div>
    </>
  );
};
