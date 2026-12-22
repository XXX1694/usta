export const FPS = 60;
export const BEAT = FPS / 2;
export const WIDTH = 1920;
export const HEIGHT = 1080;

export const beat = (count: number) => Math.round(count * BEAT);

export const CUTS = {
  phone: 0,
  brand: 16,
  touch: 26,
  board: 40,
  report: 50,
  home: 56,
  facts: 64,
  close: 76,
  end: 88,
};

export const TOTAL = beat(CUTS.end);
