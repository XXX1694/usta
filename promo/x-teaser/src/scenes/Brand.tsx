import { interpolate, useCurrentFrame } from "remotion";
import { color, glide, sans, settle } from "../look";
import { ProudEagle } from "../parts/Eagle";
import { Ornament } from "../parts/Ornament";
import { Words } from "../parts/Words";
import { beat, CUTS, FPS, HEIGHT, WIDTH } from "../time";

const hold = { extrapolateLeft: "clamp", extrapolateRight: "clamp" } as const;

export const Brand = () => {
  const frame = useCurrentFrame();
  const seconds = frame / FPS;
  const wave = interpolate(frame, [0, 78], [0, 1450], { easing: (share) => 1 - (1 - share) ** 2.2, ...hold });
  const fold = interpolate(frame, [beat(3.4), beat(5)], [0, 1], { easing: glide, ...hold });
  const punch = interpolate(frame, [0, 26], [336, 318], { easing: settle, ...hold });
  const name = interpolate(frame, [beat(4.2), beat(4.2) + 44], [0, 1], { easing: settle, ...hold });
  const leave = interpolate(frame, [beat(CUTS.touch - CUTS.brand) - 14, beat(CUTS.touch - CUTS.brand)], [1, 0], hold);
  const side = punch + (226 - punch) * fold;
  return (
    <div style={{ position: "absolute", inset: 0, opacity: leave }}>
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
      <div
        style={{
          position: "absolute",
          left: 800,
          top: 340,
          fontFamily: sans,
          fontSize: 236,
          fontWeight: 650,
          letterSpacing: "-0.05em",
          lineHeight: 1,
          color: color.text,
          opacity: name,
          transform: `translateX(${(1 - name) * -70}px)`,
        }}
      >
        Usta
      </div>
      <div style={{ position: "absolute", left: 0, right: 0, top: 648, textAlign: "center" }}>
        <Words text="The first Kazakh agentic IDE" at={beat(5)} size={76} />
      </div>
      <div style={{ position: "absolute", left: 0, right: 0, top: 754, textAlign: "center" }}>
        <Words text="ұста: a master craftsman, in Kazakh" at={beat(6)} size={38} weight={450} tint={color.quiet} />
      </div>
    </div>
  );
};
