import { interpolate, useCurrentFrame } from "remotion";
import { color, HANDLE, sans } from "../look";
import { ProudEagle } from "../parts/Eagle";
import { Ornament } from "../parts/Ornament";
import { Words } from "../parts/Words";
import { beat, FPS, HEIGHT, WIDTH } from "../time";

const hold = { extrapolateLeft: "clamp", extrapolateRight: "clamp" } as const;

export const Close = () => {
  const frame = useCurrentFrame();
  const seconds = frame / FPS;
  const wave = interpolate(frame, [0, 90], [0, 1500], { easing: (share) => 1 - (1 - share) ** 2.2, ...hold });
  const rest = interpolate(frame, [30, 110], [0.6, 0.3], hold);
  return (
    <>
      <Ornament left={960} top={540} width={WIDTH} height={HEIGHT} wave={wave} seconds={seconds} strength={rest} ground={0.4} hollow={130} />
      <ProudEagle left={960} top={258} side={212} seconds={seconds + 0.18} id="close" />
      <div style={{ position: "absolute", left: 0, right: 0, top: 410, textAlign: "center" }}>
        <Words text="Follow the build" at={8} size={150} weight={650} />
        <Words text={HANDLE} at={beat(1.6)} size={96} tint={color.agent} style={{ marginTop: 18 }} />
      </div>
      <div style={{ position: "absolute", left: 0, right: 0, top: 850, textAlign: "center", fontFamily: sans }}>
        <Words text="Usta, the first Kazakh agentic IDE. Coming to macOS." at={beat(3)} size={44} weight={450} tint={color.quiet} />
      </div>
    </>
  );
};
