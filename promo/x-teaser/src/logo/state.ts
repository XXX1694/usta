export const good = "#5cd67a";

export const clamp = (value: number, low = 0, high = 1) => Math.max(low, Math.min(high, value));
export const smooth = (value: number) => {
  const share = clamp(value);
  return share * share * (3 - 2 * share);
};
export const chance = (seed: number) => {
  const wave = Math.sin(seed * 127.1 + 311.7) * 43758.5453;
  return wave - Math.floor(wave);
};
