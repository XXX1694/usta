import type { ReactNode } from "react";
import { interpolate, Sequence, useCurrentFrame } from "remotion";
import { color, sans, settle } from "../look";
import { AppWindow, Only } from "../parts/AppWindow";
import { ReadingEagle, ThinkingEagle, WritingEagle } from "../parts/Eagle";
import { Words } from "../parts/Words";
import { beat, FPS, HEIGHT, WIDTH } from "../time";

const HOLD = beat(2);
const STATES = beat(4);
const COMPOSER = { x: 300, y: 752, width: 652, height: 140 };
const CHECKS = { x: 300, y: 252, width: 652, height: 160 };

type Pane = typeof COMPOSER;

const hold = { extrapolateLeft: "clamp", extrapolateRight: "clamp" } as const;

const Proof = ({ pane, from }: { pane: Pane; from: number }) => {
  const frame = useCurrentFrame();
  const zoom = 1.9 + frame * 0.0012;
  return (
    <AppWindow film="a-pair" from={from} view={{ x: pane.x + pane.width / 2, y: pane.y + pane.height / 2, zoom, left: WIDTH / 2, top: 700 }}>
      <Only pane={pane} />
    </AppWindow>
  );
};

const Quiet = ({ text }: { text: string }) => (
  <div style={{ position: "absolute", left: 0, right: 0, top: 620, textAlign: "center" }}>
    <Words text={text} at={6} size={56} weight={450} tint={color.quiet} />
  </div>
);

const Fact = ({ text, children, low }: { text: string; children: ReactNode; low?: boolean }) => {
  const frame = useCurrentFrame();
  const enter = interpolate(frame, [2, 24], [0, 1], { easing: settle, ...hold });
  return (
    <div style={{ position: "absolute", width: WIDTH, height: HEIGHT }}>
      <div style={{ position: "absolute", inset: 0, opacity: enter }}>{children}</div>
      <div style={{ position: "absolute", left: 0, right: 0, top: low ? 430 : 330, textAlign: "center", whiteSpace: "nowrap" }}>
        <Words text={text} at={-8} size={146} weight={650} step={2} />
      </div>
    </div>
  );
};

const DOES = [
  { word: "reads", Eagle: ReadingEagle },
  { word: "writes", Eagle: WritingEagle },
  { word: "thinks", Eagle: ThinkingEagle },
];

const States = () => {
  const frame = useCurrentFrame();
  return (
    <>
      <div style={{ position: "absolute", left: 0, right: 0, top: 148, textAlign: "center" }}>
        <Words text="See what every agent does." at={-6} size={104} weight={650} step={2} />
      </div>
      {DOES.map(({ word, Eagle }, index) => {
        const enter = interpolate(frame, [index * 9, index * 9 + 24], [0, 1], { easing: settle, ...hold });
        const left = [350, 1010, 1570][index];
        return (
          <div key={word} style={{ opacity: enter }}>
            <Eagle left={left} top={560} side={300} seconds={frame / FPS + 0.7} id={word} />
            <div style={{ position: "absolute", left: left - 280, width: 560, top: 790, textAlign: "center", fontFamily: sans, fontSize: 60, letterSpacing: "-0.02em", color: color.quiet }}>
              {word}
            </div>
          </div>
        );
      })}
    </>
  );
};

const FACTS = [
  <Fact key="claude" text="Your own Claude Code.">
    <Proof pane={COMPOSER} from={330} />
  </Fact>,
  <Fact key="tests" text="Tests after every turn.">
    <Proof pane={CHECKS} from={330} />
  </Fact>,
  <Fact key="rust" text="Native Rust. No Electron." low>
    <Quiet text="Drawn on the GPU with GPUI" />
  </Fact>,
  <Fact key="open" text="Open source." low>
    <Quiet text="MIT or Apache-2.0" />
  </Fact>,
];

export const Facts = () => (
  <>
    <Sequence durationInFrames={STATES} premountFor={30}>
      <States />
    </Sequence>
    {FACTS.map((fact, index) => (
      <Sequence key={fact.key} from={STATES + index * HOLD} durationInFrames={HOLD} premountFor={30}>
        {fact}
      </Sequence>
    ))}
  </>
);
