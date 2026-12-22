import { beat, CUTS } from "./time";

export type Sound = { at: number; file: string; level: number; length: number };

const SOFT_PEAK = 44;
const DEEP_PEAK = 62;

const soft = (peak: number, level: number): Sound => ({ at: peak - SOFT_PEAK, file: "sweep-soft.wav", level, length: 200 });
const deep = (peak: number, level: number): Sound => ({ at: peak - DEEP_PEAK, file: "sweep-deep.wav", level, length: 190 });

export const FAR = beat(CUTS.brand) + 22;
export const NEAR = beat(CUTS.close) + 26;

export const SOUNDS: Sound[] = [
  soft(beat(CUTS.phone + 7.6), 0.42),
  deep(beat(CUTS.brand) - 4, 0.24),
  { at: FAR, file: "cry-far.wav", level: 0.24, length: 250 },
  soft(beat(CUTS.touch), 0.5),
  { at: beat(CUTS.touch) + 58, file: "switch-tap.mp3", level: 0.3, length: 40 },
  soft(beat(CUTS.board) + 40, 0.42),
  deep(beat(CUTS.report) - 2, 0.2),
  { at: beat(CUTS.report) + 10, file: "switch-click-quick.mp3", level: 0.32, length: 40 },
  soft(beat(CUTS.home + 2.6), 0.36),
  deep(beat(CUTS.states) - 2, 0.2),
  deep(beat(CUTS.facts) - 2, 0.2),
  soft(beat(CUTS.facts + 7), 0.4),
  soft(beat(CUTS.close) + 12, 0.42),
  { at: NEAR, file: "cry-near.wav", level: 0.36, length: 310 },
];
