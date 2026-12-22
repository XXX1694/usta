import { interpolate, useCurrentFrame } from "remotion";
import { color, HANDLE, sans } from "../look";
import { MIDDLE, PUPIL } from "../logo/shape";
import { COVERS, Dot } from "../parts/Dot";
import { ProudEagle } from "../parts/Eagle";
import { Ornament } from "../parts/Ornament";
import { Words } from "../parts/Words";
import { beat, CUTS, FPS, HEIGHT, WIDTH } from "../time";

const LONG = beat(CUTS.end - CUTS.close);
const FALLS = 26;
const EAGLE = { left: 960, top: 272, side: 236 };
const EYE = {
  left: EAGLE.left + (EAGLE.side * (PUPIL.x - MIDDLE.x)) / MIDDLE.side,
  top: EAGLE.top + (EAGLE.side * (PUPIL.y - MIDDLE.y)) / MIDDLE.side,
};

const hold = { extrapolateLeft: "clamp", extrapolateRight: "clamp" } as const;

export const Close = () => {
  const frame = useCurrentFrame();
  const seconds = frame / FPS;
  const fall = interpolate(frame, [0, FALLS], [1, 0], { easing: (share) => 1 - (1 - share) ** 2.3, ...hold });
  const after = Math.max(0, frame - FALLS + 6);
  const wave = interpolate(after, [0, 90], [0, 1500], { easing: (share) => 1 - (1 - share) ** 2.2, ...hold });
  const rest = interpolate(after, [30, 110], [0.7, 0.3], hold);
  return (
    <div style={{ position: "absolute", inset: 0, transform: `scale(${1 + 0.035 * (frame / LONG)})` }}>
      <Ornament left={960} top={540} width={WIDTH} height={HEIGHT} wave={wave} seconds={seconds} strength={rest} ground={0.4} hollow={150} clear={{ left: EAGLE.left, top: EAGLE.top, radius: 176 }} />
      <ProudEagle {...EAGLE} seconds={Math.max(0, (frame - FALLS) / FPS + 0.16)} id="close" />
      <Dot {...EYE} radius={COVERS * fall ** 1.5 + (frame < FALLS ? 10 : 0)} />
      <div style={{ position: "absolute", left: 0, right: 0, top: 430, textAlign: "center" }}>
        <Words text="Follow the build" at={FALLS + 14} size={156} weight={680} />
        <Words text={HANDLE} at={FALLS + 40} size={100} tint={color.agent} style={{ marginTop: 16 }} />
      </div>
      <div style={{ position: "absolute", left: 0, right: 0, top: 866, textAlign: "center", fontFamily: sans }}>
        <Words text="The first Kazakh agentic IDE. New beta coming soon." at={FALLS + 84} size={44} weight={450} tint={color.quiet} step={2} />
      </div>
    </div>
  );
};
