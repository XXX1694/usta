import { interpolate, useCurrentFrame } from "remotion";
import { color, sans, settle } from "../look";
import { ReadingEagle, ThinkingEagle, WritingEagle } from "../parts/Eagle";
import { Words } from "../parts/Words";
import { beat, CUTS, FPS } from "../time";

const DOES = [
  { word: "reads", Eagle: ReadingEagle, left: 350, ahead: 0.7 },
  { word: "writes", Eagle: WritingEagle, left: 1010, ahead: 0.12 },
  { word: "thinks", Eagle: ThinkingEagle, left: 1570, ahead: 0.3 },
];
const LONG = beat(CUTS.facts - CUTS.states);

const hold = { extrapolateLeft: "clamp", extrapolateRight: "clamp" } as const;

export const States = () => {
  const frame = useCurrentFrame();
  return (
    <div style={{ position: "absolute", inset: 0, transform: `scale(${1 + 0.03 * (frame / LONG)})` }}>
      <div style={{ position: "absolute", left: 0, right: 0, top: 138, textAlign: "center" }}>
        <Words text="See what every agent does." at={14} size={112} weight={650} step={2} />
      </div>
      {DOES.map(({ word, Eagle, left, ahead }, index) => {
        const land = interpolate(frame, [index * 4 - 9, index * 4 + 26], [0, 1], { easing: settle, ...hold });
        return (
          <div key={word} style={{ opacity: Math.min(1, land * 2.4), transformOrigin: `${left}px 580px`, transform: `scale(${1.9 - 0.9 * land})` }}>
            <Eagle left={left} top={580} side={320} seconds={frame / FPS + ahead} id={word} />
            <div style={{ position: "absolute", left: left - 280, width: 560, top: 806, textAlign: "center", fontFamily: sans, fontSize: 62, letterSpacing: "-0.02em", color: color.quiet, opacity: land }}>{word}</div>
          </div>
        );
      })}
    </div>
  );
};
