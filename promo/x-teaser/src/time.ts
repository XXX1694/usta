export const FPS = 60;
export const BEAT = FPS / 2;
export const WIDTH = 1920;
export const HEIGHT = 1080;

export const beat = (count: number) => Math.round(count * BEAT);

export const CUTS = {
  phone: 0,
  brand: 12,
  touch: 20,
  board: 28,
  report: 38,
  home: 44,
  states: 52,
  facts: 58,
  close: 68,
  end: 80,
};

export const TOTAL = beat(CUTS.end);
