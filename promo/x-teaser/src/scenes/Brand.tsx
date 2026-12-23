import { interpolate, useCurrentFrame } from "remotion";
import { color, glide, plunge, settle } from "../look";
import { COVERS, Dot } from "../parts/Dot";
import { ProudEagle } from "../parts/Eagle";
import { Ornament } from "../parts/Ornament";
import { Words } from "../parts/Words";
import { Wordmark } from "../parts/Wordmark";
import { beat, CUTS, FPS, HEIGHT, WIDTH } from "../time";

const LONG = beat(CUTS.touch - CUTS.brand);
const FLIES = LONG - 24;
const SPARK = { left: 883, top: 480, radius: 23.6 };

const hold = { extrapolateLeft: "clamp", extrapolateRight: "clamp" } as const;

export const Brand = () => {
  const frame = useCurrentFrame();
  const seconds = frame / FPS;
  const wave = interpolate(frame, [0, 74], [0, 1450], { easing: (share) => 1 - (1 - share) ** 2.2, ...hold });
  const fold = interpolate(frame, [beat(2.1), beat(3.5)], [0, 1], { easing: glide, ...hold });
  const punch = interpolate(frame, [0, 26], [336, 318], { easing: settle, ...hold });
  const name = interpolate(frame, [beat(2.8), beat(2.8) + 40], [0, 1], { easing: settle, ...hold });
  const spark = interpolate(frame, [beat(3.5), beat(3.5) + 8, beat(3.5) + 24], [0, 1.4, 1], hold);
  const fly = interpolate(frame, [FLIES, LONG], [0, 1], { easing: plunge, ...hold });
  const side = punch + (226 - punch) * fold;
  return (
    <>
      <div style={{ position: "absolute", inset: 0, transformOrigin: `${SPARK.left}px ${SPARK.top}px`, transform: `scale(${1 + 0.02 * (frame / LONG) + fly * 1.6})` }}>
        <Ornament
          left={960}
          top={540}
          width={WIDTH}
          height={HEIGHT}
          wave={wave}
          seconds={seconds}
          strength={1 - fold * 0.86}
          ground={1 - fold * 0.6}
          hollow={186}
          scale={1.1}
        />
        <ProudEagle left={960 - fold * 306} top={540 - fold * 76} side={side} seconds={seconds + 0.18} id="brand" />
        <Wordmark size={236} spark={spark} style={{ position: "absolute", left: 800, top: 340, opacity: name, transform: `translateX(${(1 - name) * -70}px)` }} />
        <div style={{ position: "absolute", left: 0, right: 0, top: 648, textAlign: "center" }}>
          <Words text="The first Kazakh agentic IDE" at={beat(3.6)} size={76} />
        </div>
        <div style={{ position: "absolute", left: 0, right: 0, top: 754, textAlign: "center" }}>
          <Words text="ұста: a master craftsman, in Kazakh" at={beat(4.2)} size={38} weight={450} tint={color.quiet} />
        </div>
      </div>
      {fly > 0 && <Dot left={SPARK.left} top={SPARK.top} radius={SPARK.radius + (COVERS - SPARK.radius) * fly ** 2} />}
    </>
  );
};
