import { beat, CUTS } from "./time";

export type Sound = { at: number; file: string; level: number; length: number };

export const SOUNDS: Sound[] = [
  { at: beat(CUTS.phone + 6.4), file: "air-woosh-deep", level: 0.35, length: 120 },
  { at: beat(CUTS.phone + 10.9), file: "whoosh-fast", level: 0.42, length: 60 },
  { at: beat(CUTS.brand) + 22, file: "cry", level: 0.2, length: 320 },
  { at: beat(CUTS.touch) - 26, file: "air-woosh-quick", level: 0.42, length: 70 },
  { at: beat(CUTS.touch) + 58, file: "switch-tap", level: 0.55, length: 40 },
  { at: beat(CUTS.board) + 12, file: "air-woosh-deep", level: 0.34, length: 120 },
  { at: beat(CUTS.report) - 24, file: "whoosh-fast", level: 0.42, length: 60 },
  { at: beat(CUTS.report) + 8, file: "switch-click-quick", level: 0.5, length: 40 },
  { at: beat(CUTS.report + 2.6), file: "bass-hit-short", level: 0.35, length: 90 },
  { at: beat(CUTS.home + 1.5), file: "air-woosh-deep", level: 0.3, length: 120 },
  { at: beat(CUTS.states) - 24, file: "whoosh-fast", level: 0.4, length: 60 },
  { at: beat(CUTS.facts + 7) - 13, file: "air-woosh-quick", level: 0.34, length: 60 },
  { at: beat(CUTS.close) - 4, file: "air-woosh-quick", level: 0.4, length: 70 },
  { at: beat(CUTS.close) + 26, file: "cry", level: 0.5, length: 320 },
];
