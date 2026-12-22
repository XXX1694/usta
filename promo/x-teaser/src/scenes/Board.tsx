import { interpolate, useCurrentFrame } from "remotion";
import { viewAt, type Shot } from "../camera";
import { glide, plunge } from "../look";
import { AppWindow, type Pane } from "../parts/AppWindow";
import { Browser } from "../parts/Browser";
import { Face, glassOf, Thickness, type Device } from "../parts/Device";
import { Space } from "../parts/Space";
import { Words } from "../parts/Words";
import { beat, CUTS } from "../time";

const PHONES: Device[] = [
  { kind: "iphone", x: 536, y: 229.5, width: 127.5, height: 265.5 },
  { kind: "iphone", x: 684, y: 229.5, width: 127.5, height: 265.5 },
  { kind: "pixel", x: 832, y: 230, width: 127.5, height: 264.5 },
  { kind: "pixel", x: 980, y: 230, width: 127.5, height: 264.5 },
];
const PAGES: Pane[] = [
  { x: 1128, y: 223.5, width: 128, height: 277.5, round: 4.5 },
  { x: 1276, y: 223.5, width: 128, height: 277.5, round: 4.5 },
];
const NAMES: Pane = { x: 505, y: 166, width: 935, height: 49, round: 0 };
const STEPS: Pane = { x: 505, y: 506, width: 935, height: 48, round: 0 };
const CLIPS = [NAMES, STEPS, ...PHONES.map(glassOf), ...PAGES];
const LONG = beat(CUTS.report - CUTS.board);
const WIDE = 112;
const DIVES = LONG - 34;

const even = (share: number) => share;
const hold = { extrapolateLeft: "clamp", extrapolateRight: "clamp" } as const;

const SHOTS: Shot[] = [
  { at: 0, x: 600, y: 362, zoom: 2.5, left: 960, top: 540 },
  { at: 14, x: 604, y: 362, zoom: 2.46, left: 960, top: 540, ease: even },
  { at: WIDE, x: 968, y: 360, zoom: 1.88, left: 960, top: 648, ease: glide },
  { at: DIVES, x: 968, y: 360, zoom: 1.95, left: 960, top: 648, ease: even },
  { at: LONG, x: 1043.75, y: 362.25, zoom: 3.3275, left: 560, top: 540, ease: plunge },
];

export const Board = () => {
  const frame = useCurrentFrame();
  const view = viewAt(SHOTS, frame);
  const yaw = interpolate(frame, [0, 14, 62, WIDE + 30, LONG], [-6, -8, -40, -7, 0], { easing: (share) => share * share * (3 - 2 * share), ...hold });
  const pitch = interpolate(frame, [0, 62, WIDE + 30, LONG], [2, 9, 3, 0], hold);
  return (
    <>
      <Space yaw={yaw} pitch={pitch} reach={2000}>
        <AppWindow
          film="d-board"
          view={view}
          from={30}
          rate={1.28}
          clips={CLIPS}
          behind={PHONES.map((device) => (
            <Thickness key={device.x} device={device} zoom={view.zoom} />
          ))}
        >
          {PHONES.map((device) => (
            <Face key={device.x} device={device} />
          ))}
          {PAGES.map((page) => (
            <Browser key={page.x} page={page} />
          ))}
        </AppWindow>
      </Space>
      <div style={{ position: "absolute", left: 0, right: 0, top: 84, textAlign: "center" }}>
        <Words text="One test. Every device. Zero tokens." at={WIDE - 34} until={beat(6.3)} size={104} />
        <Words text="Dark mode and large text too." at={beat(6.3)} until={DIVES + 12} size={104} />
      </div>
    </>
  );
};
