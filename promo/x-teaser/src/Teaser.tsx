import { AbsoluteFill, Html5Audio, interpolate, Sequence, staticFile } from "remotion";
import type { ComponentType } from "react";
import { color } from "./look";
import { Board } from "./scenes/Board";
import { Brand } from "./scenes/Brand";
import { Close, FALLS } from "./scenes/Close";
import { Facts } from "./scenes/Facts";
import { Home } from "./scenes/Home";
import { Phone } from "./scenes/Phone";
import { Report } from "./scenes/Report";
import { States } from "./scenes/States";
import { Touch } from "./scenes/Touch";
import { SOUNDS } from "./sounds";
import { beat, CUTS } from "./time";

const SCENES: [string, ComponentType, number, number][] = [
  ["Phone", Phone, CUTS.phone, CUTS.brand],
  ["Brand", Brand, CUTS.brand, CUTS.touch],
  ["Touch", Touch, CUTS.touch, CUTS.board],
  ["Board", Board, CUTS.board, CUTS.report],
  ["Report", Report, CUTS.report, CUTS.home],
  ["Home", Home, CUTS.home, CUTS.states],
  ["States", States, CUTS.states, CUTS.facts],
  ["Facts", Facts, CUTS.facts, CUTS.close],
  ["Close", Close, CUTS.close, CUTS.end],
];

const CRY = beat(CUTS.close) + FALLS;
const under = (frame: number) => interpolate(frame, [CRY - 8, CRY + 6, CRY + 100, CRY + 170], [0.9, 0.55, 0.55, 0.9], { extrapolateLeft: "clamp", extrapolateRight: "clamp" });

export const Teaser = ({ music }: { music: boolean }) => (
  <AbsoluteFill style={{ background: color.ground, overflow: "hidden" }}>
    {SCENES.map(([name, Scene, from, to]) => (
      <Sequence key={name} name={name} from={beat(from)} durationInFrames={beat(to) - beat(from)} premountFor={30}>
        <Scene />
      </Sequence>
    ))}
    {music && <Html5Audio src={staticFile("audio/score.wav")} volume={under} />}
    {SOUNDS.map(({ at, file, level, length }) => (
      <Sequence key={`${file}-${at}`} name={file} from={at} durationInFrames={length}>
        <Html5Audio src={staticFile(`audio/${file}.mp3`)} volume={level} />
      </Sequence>
    ))}
  </AbsoluteFill>
);
