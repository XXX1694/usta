import { beat, CUTS } from "./time";

export type Sound = { at: number; file: string; level: number; length: number };

export const SOUNDS: Sound[] = [
  { at: beat(CUTS.phone + 8.6), file: "air-woosh-deep", level: 0.35, length: 120 },
  { at: beat(CUTS.phone + 14.7), file: "whoosh-fast", level: 0.4, length: 60 },
  { at: beat(CUTS.touch) + 88, file: "switch-tap", level: 0.5, length: 40 },
  { at: beat(CUTS.board) - 6, file: "air-woosh-quick", level: 0.3, length: 60 },
  { at: beat(CUTS.report) + 20, file: "switch-click-quick", level: 0.5, length: 40 },
  { at: beat(CUTS.report + 2.6), file: "bass-hit-short", level: 0.35, length: 90 },
  { at: beat(CUTS.home + 2.9), file: "air-woosh-deep", level: 0.3, length: 120 },
  { at: beat(CUTS.brand) + 22, file: "cry", level: 0.2, length: 320 },
  { at: beat(CUTS.close) + 20, file: "cry", level: 0.5, length: 320 },
];
