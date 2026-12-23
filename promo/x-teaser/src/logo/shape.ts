export const HEAD =
  "M120.4 216.4C129.9 127.1 198.3 70.1 285.7 68.2C337 67.2 380.7 81.5 411.1 111.9C456.7 123.3 489 161.3 490.9 214.5C491.8 260.1 479.5 300 452.9 339.9C454.8 301.9 439.6 279.1 407.3 270.6L344.6 258.2C321.8 254.4 306.6 265.8 309.4 285.8C315.1 323.8 333.2 353.2 361.7 377.9L281.9 455.8C283.8 431.1 280 410.2 272.4 393.1L190.7 455.8C196.4 433 194.5 412.1 188.8 393.1L101.4 438.7C112.8 415.9 118.5 393.1 118.5 372.2L48.2 387.4C76.7 357 95.7 324.7 103.3 288.6L59.6 286.7C91.9 267.7 112.8 244.9 120.4 216.4Z";
export const EYE = "M245.8 146.1L361.7 184.1C344.6 201.2 319.9 205 297.1 196.4C272.4 186.9 253.4 168.9 245.8 146.1Z";
export const PUPIL = { x: 301.5, y: 178.1 };
export const VIEW = "56 48 428 428";
export const MIDDLE = { x: 270, y: 262, side: 428 };

type Sway = { x: number; y: number };

export const swaying = (tips: [Sway, Sway, Sway, Sway, Sway]) =>
  `M120.4 216.4C129.9 127.1 198.3 70.1 285.7 68.2C337 67.2 380.7 81.5 411.1 111.9C456.7 123.3 489 161.3 490.9 214.5C491.8 260.1 479.5 300 452.9 339.9C454.8 301.9 439.6 279.1 407.3 270.6L344.6 258.2C321.8 254.4 306.6 265.8 309.4 285.8C315.1 323.8 333.2 353.2 361.7 377.9L${281.9 + tips[0].x} ${455.8 + tips[0].y}C${283.8 + tips[0].x * 0.6} 431.1 280 410.2 272.4 393.1L${190.7 + tips[1].x} ${455.8 + tips[1].y}C${196.4 + tips[1].x * 0.6} 433 194.5 412.1 188.8 393.1L${101.4 + tips[2].x} ${438.7 + tips[2].y}C${112.8 + tips[2].x * 0.6} 415.9 118.5 393.1 118.5 372.2L${48.2 + tips[3].x} ${387.4 + tips[3].y}C${76.7 + tips[3].x * 0.6} 357 95.7 324.7 103.3 288.6L${59.6 + tips[4].x} ${286.7 + tips[4].y}C${91.9 + tips[4].x * 0.6} 267.7 112.8 244.9 120.4 216.4Z`;

export const mix = (from: number, to: number, share: number) => from + (to - from) * share;

type Spot = { x: number; y: number };

const flat = (path: string): Spot[] => {
  const spots: Spot[] = [];
  for (const [, command, tail] of path.matchAll(/([MCL])([^MCLZ]*)/g)) {
    const at = tail.trim().split(/[ ,]+/).map(Number);
    const from = spots[spots.length - 1];
    if (command !== "C") {
      spots.push({ x: at[0], y: at[1] });
      continue;
    }
    for (let step = 1; step <= 14; step += 1) {
      const share = step / 14;
      const rest = 1 - share;
      const along = (start: number, first: number, second: number, end: number) =>
        rest ** 3 * start + 3 * rest ** 2 * share * first + 3 * rest * share ** 2 * second + share ** 3 * end;
      spots.push({ x: along(from.x, at[0], at[2], at[4]), y: along(from.y, at[1], at[3], at[5]) });
    }
  }
  return spots;
};

const OUTLINE = flat(HEAD);
const SLIT = flat(EYE);

const crossings = (outline: Spot[], y: number) =>
  outline
    .flatMap((from, index) => {
      const to = outline[(index + 1) % outline.length];
      return from.y > y === to.y > y ? [] : [from.x + ((y - from.y) / (to.y - from.y)) * (to.x - from.x)];
    })
    .sort((first, second) => first - second);

const holds = (outline: Spot[], x: number, y: number) => crossings(outline, y).filter((edge) => edge > x).length % 2 === 1;

export const inside = (x: number, y: number) => holds(OUTLINE, x, y) && !holds(SLIT, x, y);

export const spanAt = (y: number, reach: number) => {
  const edges = [-1, -0.5, 0, 0.5, 1].flatMap((share) => crossings(OUTLINE, y + share * reach));
  return edges.length ? { from: Math.min(...edges), to: Math.max(...edges) } : { from: 200, to: 200 };
};
