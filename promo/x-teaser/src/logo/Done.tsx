import { color } from "../look";
import { EYE, HEAD, mix, PUPIL } from "./shape";
import { good, smooth } from "./state";

const SPARK = "#eafff3";

export const LitEye = ({ glow, breath, flash, near, id }: { glow: number; breath: number; flash: number; near: number; id: string }) => (
  <>
    <defs>
      <radialGradient id={`${id}-halo`}>
        <stop offset="0" stopColor={SPARK} stopOpacity={0.95} />
        <stop offset="0.22" stopColor="#a6ffcb" stopOpacity={0.62} />
        <stop offset="0.55" stopColor={good} stopOpacity={0.22} />
        <stop offset="1" stopColor={good} stopOpacity={0} />
      </radialGradient>
      <linearGradient id={`${id}-ray`}>
        <stop offset="0" stopColor={good} stopOpacity={0} />
        <stop offset="0.5" stopColor={SPARK} stopOpacity={0.95} />
        <stop offset="1" stopColor={good} stopOpacity={0} />
      </linearGradient>
    </defs>
    <circle cx={PUPIL.x} cy={PUPIL.y} r={(118 + breath * 26 + flash * 120) * near} fill={`url(#${id}-halo)`} opacity={glow * (0.78 + 0.22 * breath)} />
    <rect x={PUPIL.x - 430 * flash} y={PUPIL.y - 7 * flash} width={860 * flash} height={14 * flash} rx={7} fill={`url(#${id}-ray)`} opacity={glow} />
    <g transform={`translate(${PUPIL.x} ${PUPIL.y}) scale(${near}) translate(${-PUPIL.x} ${-PUPIL.y})`}>
      <path d={EYE} fill={color.ground} />
      <path d={EYE} fill={SPARK} opacity={glow} />
    </g>
  </>
);

export const DoneHead = ({ age, small = false, id }: { age: number; small?: boolean; id: string }) => {
  const dimmed = smooth(age / 0.22) * (1 - 0.82 * smooth((age - 0.75) / 0.8));
  const floor = small ? 0.42 : 0.3;
  const glow = smooth((age - 0.16) / 0.2);
  const flash = smooth((age - 0.16) / 0.14) * (1 - smooth((age - 0.36) / 0.6));
  const breath = 0.5 - 0.5 * Math.cos(Math.max(0, age - 0.5) * Math.PI);
  const strength = small ? mix(1, floor, smooth(age / 0.22)) : mix(1, floor, dimmed);
  return (
    <>
      <path d={HEAD} fill={color.ground} />
      <path d={HEAD} fill={color.agent} fillOpacity={strength} />
      <LitEye glow={glow} breath={breath} flash={flash} near={small ? 1.45 : 1} id={id} />
    </>
  );
};
