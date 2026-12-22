import type { CSSProperties } from "react";
import { interpolate, useCurrentFrame } from "remotion";
import { color, plunge, sans, settle } from "../look";

type Props = {
  text: string;
  at?: number;
  until?: number;
  size?: number;
  tint?: string;
  weight?: number;
  style?: CSSProperties;
  step?: number;
};

const hold = { extrapolateLeft: "clamp", extrapolateRight: "clamp" } as const;
const RISE = 30;
const LEAVE = 11;

export const Words = ({ text, at = 0, until, size = 88, tint = color.text, weight = 600, style, step = 3 }: Props) => {
  const frame = useCurrentFrame();
  if (frame < at - 1 || (until !== undefined && frame > until + 1)) return null;
  const gone = until === undefined ? 0 : interpolate(frame, [until - LEAVE, until], [0, 1], { easing: plunge, ...hold });
  return (
    <div
      style={{
        fontFamily: sans,
        fontSize: size,
        fontWeight: weight,
        lineHeight: 1.08,
        letterSpacing: size > 60 ? "-0.036em" : "-0.014em",
        color: tint,
        ...style,
      }}
    >
      {text.split(" ").map((word, index) => {
        const share = interpolate(frame, [at + index * step, at + index * step + RISE], [0, 1], { easing: settle, ...hold });
        return (
          <span key={`${word}-${index}`}>
            <span style={{ display: "inline-block", overflow: "hidden", verticalAlign: "top", padding: "0.08em 0.07em 0.2em", margin: "-0.08em -0.07em -0.2em" }}>
              <span style={{ display: "inline-block", transform: `translateY(${(1 - share) * 128 - gone * 128}%)` }}>{word}</span>
            </span>{" "}
          </span>
        );
      })}
    </div>
  );
};
