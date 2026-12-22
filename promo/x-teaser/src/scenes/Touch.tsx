import { interpolate, useCurrentFrame } from "remotion";
import { project, viewAt, type Shot } from "../camera";
import { color, glide, settle } from "../look";
import { AppWindow, Only } from "../parts/AppWindow";
import { Words } from "../parts/Words";
import { beat, CUTS } from "../time";

const PANEL = { x: 966, y: 92, width: 474, height: 572 };
const FROM = 20;
const PRESS = 108 - FROM;
const RELEASE = 144 - FROM;

const SHOTS: Shot[] = [
  { at: 0, x: 1200, y: 385, zoom: 1.74, left: 1390, top: 560 },
  { at: beat(14), x: 1200, y: 385, zoom: 1.84, left: 1390, top: 548, ease: (share) => share },
];

const hold = { extrapolateLeft: "clamp", extrapolateRight: "clamp" } as const;

export const Touch = () => {
  const frame = useCurrentFrame();
  const view = viewAt(SHOTS, frame);
  const enter = interpolate(frame, [0, 34], [0, 1], { easing: settle, ...hold });
  const leave = interpolate(frame, [beat(CUTS.board - CUTS.touch) - 12, beat(CUTS.board - CUTS.touch)], [1, 0], hold);
  const reach = interpolate(frame, [PRESS - 52, PRESS - 12], [0, 1], { easing: glide, ...hold });
  const drag = interpolate(frame, [PRESS, RELEASE], [0, 1], { easing: (share) => share * share * (3 - 2 * share), ...hold });
  const down = frame >= PRESS && frame <= RELEASE;
  const hand = project(view, 1310 - 80 * reach - 4 * drag, 700 - 200 * reach - 190 * drag);
  return (
    <div style={{ position: "absolute", inset: 0, opacity: enter * leave }}>
      <div style={{ position: "absolute", inset: 0, transform: `translateY(${(1 - enter) * 60}px)` }}>
        <AppWindow film="c-take" view={view} from={FROM}>
          <Only pane={PANEL} />
        </AppWindow>
        <svg
          width={64}
          height={64}
          viewBox="0 0 24 24"
          style={{
            position: "absolute",
            left: hand.left - 8,
            top: hand.top - 5,
            opacity: reach,
            transform: `scale(${down ? 0.88 : 1})`,
            transformOrigin: "12% 8%",
          }}
        >
          <path d="M3 2 L3 18.2 L7.1 14.6 L9.9 21 L12.8 19.8 L10 13.5 L15.6 13.1 Z" fill="#050505" stroke="#ffffff" strokeWidth={1.3} strokeLinejoin="round" />
        </svg>
      </div>
      <div style={{ position: "absolute", left: 130, top: 372, width: 860 }}>
        <Words text="Touch the screen." at={14} size={108} />
        <Words text="The agent waits." at={PRESS + 16} size={108} tint={color.agent} style={{ marginTop: 14 }} />
        <Words
          text="Live iOS Simulator and Android emulator, inside the IDE."
          at={PRESS + 80}
          size={42}
          weight={450}
          tint={color.quiet}
          style={{ marginTop: 44, width: 640, lineHeight: 1.32 }}
        />
      </div>
    </div>
  );
};
