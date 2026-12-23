import { color } from "../look";
import { EYE, HEAD, inside, mix, PUPIL, spanAt, swaying } from "./shape";
import { chance, clamp, smooth } from "./state";

const SPARK = "#eafff3";
const MIST = "#9ffbe9";
const DEEP = "#1ea796";

export type ThinkProps = { seconds: number; small?: boolean; id: string; merge?: number };

const cycled = (seconds: number, length: number) => (((seconds / length) % 1) + 1) % 1;

const ROWS = 11;
const TOP = 60;
const STEP = 400 / ROWS;
const WRITE = 3;
const WRITTEN = 0.68;

type Token = { at: number; width: number; tint: string };

const LINES = Array.from({ length: ROWS }, (_, row) => {
  const { from, to } = spanAt(TOP + (row + 0.5) * STEP, STEP / 2);
  const tokens: Token[] = [];
  let at = from - 6;
  for (let word = 0; at < to + 6; word += 1) {
    const seed = row * 17 + word * 3 + 1;
    const width = Math.min(34 + chance(seed) * 104, to + 8 - at);
    const kind = chance(seed + 90);
    tokens.push({ at, width, tint: kind > 0.82 ? MIST : kind < 0.24 ? DEEP : color.agent });
    at += width;
  }
  return { from: from - 6, to: to + 8, tokens };
});

export const Typed = ({ seconds, id, merge = 0 }: ThinkProps) => {
  const share = cycled(seconds, WRITE);
  const joined = Math.max(merge, smooth((share - WRITTEN) / 0.09) * (1 - smooth((share - 0.93) / 0.06)));
  const gone = merge > 0 ? 0 : smooth((share - 0.93) / 0.07);
  const pen = (share / WRITTEN) * (ROWS + 0.4);
  const glint = smooth((share - WRITTEN) / 0.06) * (1 - smooth((share - 0.86) / 0.08)) * (1 - merge);
  return (
    <>
      <clipPath id={`${id}-head`}>
        <path d={HEAD} />
      </clipPath>
      <path d={HEAD} fill={color.agent} fillOpacity={0.13 * (1 - merge)} />
      <g clipPath={`url(#${id}-head)`} opacity={1 - gone}>
        {LINES.map(({ from, to, tokens }, row) => {
          const done = clamp((pen - row) / 1.12);
          const edge = mix(from, to, Math.max(merge, 1 - (1 - done) ** 1.25));
          const gap = 10 * (1 - joined);
          const y = TOP + row * STEP + gap / 2;
          const height = STEP - gap + 0.8 * joined;
          const typing = done > 0 && done < 1 && merge < 0.05;
          return (
            <g key={row}>
              {tokens.map(({ at, width, tint }, word) => {
                const long = Math.min(width, edge - at) - 9 * (1 - joined) + 0.8 * joined;
                return long <= 0 ? null : (
                  <g key={word}>
                    <rect x={at} y={y} width={long} height={height} rx={7 * (1 - joined)} fill={tint} />
                    <rect x={at} y={y} width={long} height={height} fill={color.agent} opacity={joined} />
                  </g>
                );
              })}
              {typing && <rect x={edge - 4} y={y - 3} width={15} height={height + 6} rx={4} fill={SPARK} />}
            </g>
          );
        })}
      </g>
      <path d={HEAD} fill={color.agent} opacity={smooth((joined - 0.86) / 0.14) * (1 - gone)} />
      <path d={EYE} fill={color.ground} />
      <path d={EYE} fill={SPARK} opacity={glint} />
    </>
  );
};

const GRID = 19;
const MIND = { x: 262, y: 176 };
const FAR = 330;
const PULSE = 1.5;

const DOTS = Array.from({ length: 27 }, (_, row) => {
  const y = 56 + row * GRID * 0.866;
  return Array.from({ length: 27 }, (_, column) => ({ x: 24 + (column + (row % 2) / 2) * GRID, y }));
})
  .flat()
  .filter(({ x, y }) => [-5, 5].every((step) => inside(x + step, y) && inside(x, y + step)));

const wind = (seconds: number, x: number, y: number) => Math.sin(seconds * 2.6 - y * 0.013) * 9 * clamp((230 - x) / 190);

const swayed = (seconds: number) => {
  const tip = (x: number, y: number) => ({ x: wind(seconds, x, y) * 1.15, y: wind(seconds, x, y) * -0.3 });
  return swaying([tip(282, 456), tip(191, 456), tip(101, 439), tip(48, 387), tip(60, 287)]);
};

export const Shining = ({ seconds, merge = 0 }: ThinkProps) => {
  const beat = cycled(seconds, PULSE);
  const spark = smooth(beat / 0.1) * (1 - smooth((beat - 0.14) / 0.42));
  const shown = 1 - merge;
  return (
    <>
      <path d={swayed(seconds)} fill={color.agent} fillOpacity={mix(0.13, 1, merge)} />
      {DOTS.map(({ x, y }) => {
        const away = Math.hypot(x - MIND.x, y - MIND.y) / FAR;
        const wave = [0, 1].reduce((sum, back) => {
          const front = (beat + back) * 0.82;
          return sum + Math.exp(-(((away - front) / (away > front ? 0.05 : 0.17)) ** 2)) * (1 - 0.45 * back);
        }, 0);
        const lift = clamp(wave);
        return (
          <circle
            key={`${x}-${y}`}
            cx={x + wind(seconds, x, y)}
            cy={y - wind(seconds, x, y) * 0.26}
            r={3 + 5.4 * lift}
            fill={lift > 0.8 ? SPARK : lift > 0.5 ? MIST : color.agent}
            opacity={(0.42 + 0.58 * lift) * shown}
          />
        );
      })}
      <path d={EYE} fill={color.ground} />
      <path d={EYE} fill={SPARK} opacity={(0.22 + 0.78 * spark) * shown} />
    </>
  );
};

const SCREEN = { x: 548, y: 66, row: 45, rows: 8 };
const READ = 0.44;

const CODE = Array.from({ length: SCREEN.rows }, (_, row) => {
  const indent = [0, 1, 2, 2, 1, 1, 2, 0][row] * 22;
  const words: { at: number; width: number }[] = [];
  let at = indent;
  for (let word = 0; word < (row % 3 === 0 ? 2 : 3); word += 1) {
    const width = 30 + chance(row * 5 + word + 1) * 48;
    words.push({ at, width });
    at += width + 13;
  }
  return { words, from: indent, to: at - 13 };
});

export const Scanning = ({ seconds, id, merge = 0 }: ThinkProps) => {
  const total = SCREEN.rows * READ;
  const now = ((seconds % total) + total) % total;
  const row = Math.min(SCREEN.rows - 1, Math.floor(now / READ));
  const along = smooth((now / READ - row) / 0.84);
  const jump = smooth((now / READ - row - 0.84) / 0.16);
  const line = CODE[row];
  const next = CODE[(row + 1) % SCREEN.rows];
  const height = (index: number) => SCREEN.y + index * SCREEN.row + 9;
  const look = {
    x: SCREEN.x + mix(mix(line.from, line.to, along), next.from, jump),
    y: mix(height(row), height((row + 1) % SCREEN.rows), jump),
  };
  const shown = 1 - merge;
  const turn = Math.atan2(look.y - PUPIL.y, look.x - PUPIL.x) * (180 / Math.PI);
  const nod = clamp((turn - 14) * 0.2, -5, 5) * shown;
  const eye = { x: PUPIL.x + 6, y: PUPIL.y + nod * 1.6 };
  const reach = Math.hypot(look.x - eye.x, look.y - eye.y);
  const ahead = { x: (look.x - eye.x) / reach, y: (look.y - eye.y) / reach };
  const cone = (wide: number) => {
    const end = { x: look.x + ahead.x * 26, y: look.y + ahead.y * 26 };
    return `M${eye.x} ${eye.y}L${end.x - ahead.y * wide} ${end.y + ahead.x * wide}L${end.x + ahead.y * wide} ${end.y - ahead.x * wide}Z`;
  };
  return (
    <>
      <radialGradient id={`${id}-beam`} gradientUnits="userSpaceOnUse" cx={eye.x} cy={eye.y} r={reach + 30}>
        <stop offset="0" stopColor={SPARK} stopOpacity={0.9} />
        <stop offset="0.45" stopColor={MIST} stopOpacity={0.45} />
        <stop offset="1" stopColor={color.agent} stopOpacity={0} />
      </radialGradient>
      <g opacity={shown * (1 - 0.55 * jump)}>
        <path d={cone(38)} fill={`url(#${id}-beam)`} opacity={0.45} />
        <path d={cone(17)} fill={`url(#${id}-beam)`} />
      </g>
      {CODE.map(({ words, from, to }, index) => {
        const since = (now - index * READ + total) % total;
        return words.map(({ at, width }) => {
          const met = clamp((since / READ / 0.84 - (at - from) / Math.max(1, to - from)) / 0.3);
          const lit = since < READ * 5 ? smooth(met) * (1 - smooth((since - READ * 0.9) / (READ * 3.4))) : 0;
          return (
            <g key={`${index}-${at}`} opacity={shown}>
              <rect x={SCREEN.x + at} y={height(index) - 9} width={width} height={18} rx={9} fill={color.agent} fillOpacity={0.2 + 0.5 * lit} />
              <rect x={SCREEN.x + at} y={height(index) - 9} width={width} height={18} rx={9} fill={SPARK} fillOpacity={lit * lit} />
            </g>
          );
        });
      })}
      <g transform={`rotate(${nod} 200 430)`}>
        <path d={HEAD} fill={color.agent} />
        <path d={EYE} fill={color.ground} />
        <path d={EYE} fill={SPARK} opacity={shown} />
      </g>
    </>
  );
};
