import { color } from "../look";
import { EYE, HEAD, mix } from "./shape";
import { chance, clamp, smooth } from "./state";

const SPARK = "#eafff3";
const EYE_AT = { x: 299, y: 184 };

export type ThinkProps = { seconds: number; small?: boolean; id: string; merge?: number };

export const Typed = ({ seconds, small = false, id, merge = 0 }: ThinkProps) => {
  const rows = small ? 6 : 10;
  const top = 46;
  const step = 432 / rows;
  const gap = (small ? 22 : 11) * (1 - merge);
  const cycle = 2.4;
  return (
    <>
      <path d={HEAD} fill={color.agent} fillOpacity={0.16 * (1 - merge)} />
      {Array.from({ length: rows }, (_, row) => {
        const phase = (((seconds / cycle - row / rows) % 1) + 1) % 1;
        const written = clamp(phase / (0.34 + chance(row + 2) * 0.12));
        const wiped = smooth((phase - 0.9) / 0.1);
        const share = Math.max(merge, Math.max(0, mix(0, 1, 1 - (1 - written) ** 1.6) - wiped));
        const width = 412 * share;
        const y = top + row * step;
        const typing = written < 1 && merge < 0.05;
        return (
          <g key={row}>
            <clipPath id={`${id}-row-${row}`}>
              <rect x={64} y={y + gap / 2} width={width} height={step - gap + 0.6 * merge} rx={(small ? 12 : 9) * (1 - merge)} />
            </clipPath>
            <path d={HEAD} fill={color.agent} clipPath={`url(#${id}-row-${row})`} />
            {typing && (
              <g clipPath={`url(#${id}-head)`}>
                <rect x={64 + width - (small ? 44 : 26)} y={y + gap / 2} width={small ? 44 : 26} height={step - gap} rx={small ? 12 : 8} fill={SPARK} />
              </g>
            )}
          </g>
        );
      })}
      <clipPath id={`${id}-head`}>
        <path d={HEAD} />
      </clipPath>
      <path d={EYE} fill={color.ground} />
    </>
  );
};

const swayed = (seconds: number) => {
  const wave = (index: number) => Math.sin(seconds * 3.4 - index * 0.9) * 13;
  return `M92 232C92 130 174 54 278 54C388 54 466 132 466 238C466 270 460 296 447 322C440 288 416 266 380 266H318C303 266 295 274 297 288C301 334 320 370 350 400L${262 + wave(0) * 0.7} ${470 + wave(0) * 0.2}V404L${170 + wave(1)} ${470 + wave(1) * 0.2}V398L${74 + wave(2) * 1.25} ${458 - wave(2) * 0.3}C88 400 92 330 92 232Z`;
};

export const Shining = ({ seconds, small = false, id, merge = 0 }: ThinkProps) => {
  const run = (seconds / 1.7) % 1;
  const at = mix(-0.22, 1.24, run);
  const met = smooth(1 - Math.abs(run - 0.6) / 0.2);
  const shape = swayed(seconds);
  const wide = small ? 0.34 : 0.26;
  const stop = (offset: number, strength: number, tint: string) => <stop offset={clamp(offset)} stopColor={tint} stopOpacity={strength} />;
  return (
    <>
      <linearGradient id={`${id}-light`} gradientUnits="userSpaceOnUse" x1={90} y1={450} x2={430} y2={80}>
        {stop(at - wide, 0, color.agent)}
        {stop(at - wide * 0.4, 0.95, color.agent)}
        {stop(at, 1, SPARK)}
        {stop(at + wide * 0.16, 0.9, color.agent)}
        {stop(at + wide * 0.4, 0, color.agent)}
      </linearGradient>
      <path d={shape} fill={color.agent} fillOpacity={mix(small ? 0.42 : 0.34, 1, merge)} />
      <path d={shape} fill={`url(#${id}-light)`} opacity={1 - merge} />
      <path d={EYE} fill={color.ground} />
      <path d={EYE} fill={SPARK} opacity={met * (1 - merge)} />
    </>
  );
};

const CODE = Array.from({ length: 8 }, (_, row) => {
  let left = 530 + (row % 3) * 22;
  return Array.from({ length: 2 + (row % 2) }, (_, word) => {
    const width = 30 + chance(row * 5 + word + 1) * 46;
    const at = left;
    left += width + 14;
    return { at, width };
  });
});

export const Scanning = ({ seconds, small = false, id, merge = 0 }: ThinkProps) => {
  const turn = (seconds / 2.6) % 1;
  const swing = -Math.cos(turn * Math.PI * 2);
  const angle = swing * 19 + 5;
  const reach = small ? 330 : 600;
  const spread = small ? 11 : 7;
  const edge = (degrees: number) => {
    const radians = (degrees * Math.PI) / 180;
    return `${EYE_AT.x + Math.cos(radians) * reach} ${EYE_AT.y + Math.sin(radians) * reach}`;
  };
  const shown = 1 - merge;
  const flicker = 0.95 + 0.05 * Math.sin(seconds * 21);
  return (
    <>
      {!small &&
        CODE.map((words, row) => {
          const y = 52 + row * 44;
          const seen = Math.atan2(y + 8 - EYE_AT.y, 640 - EYE_AT.x) * (180 / Math.PI);
          const lit = smooth(1 - Math.abs(seen - angle) / 11);
          return words.map(({ at, width }) => <rect key={`${row}-${at}`} x={at} y={y} width={width} height={16} rx={8} fill={lit > 0.5 ? SPARK : color.agent} fillOpacity={(0.16 + lit * 0.8) * shown} />);
        })}
      <g transform={`rotate(${swing * 3.4 * shown} 200 430)`}>
        <path d={HEAD} fill={color.agent} />
        <path d={EYE} fill={color.ground} />
        <path d={EYE} fill={SPARK} opacity={shown * flicker} />
      </g>
      <radialGradient id={`${id}-beam`} gradientUnits="userSpaceOnUse" cx={EYE_AT.x} cy={EYE_AT.y} r={reach}>
        <stop offset="0" stopColor={SPARK} stopOpacity={0.95} />
        <stop offset="0.3" stopColor="#9ffbe9" stopOpacity={0.5} />
        <stop offset="1" stopColor={color.agent} stopOpacity={0} />
      </radialGradient>
      <path d={`M${EYE_AT.x} ${EYE_AT.y}L${edge(angle - spread)}L${edge(angle + spread)}Z`} fill={`url(#${id}-beam)`} opacity={shown * flicker} />
    </>
  );
};
