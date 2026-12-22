import type { CSSProperties } from "react";
import { interpolate, useCurrentFrame } from "remotion";
import { color, sans, settle } from "../look";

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

export const Words = ({ text, at = 0, until, size = 88, tint = color.text, weight = 600, style, step = 3 }: Props) => {
  const frame = useCurrentFrame();
  const gone = until === undefined ? 0 : interpolate(frame, [until - 10, until], [0, 1], { extrapolateLeft: "clamp", extrapolateRight: "clamp" });
  if (frame < at - 1 || gone === 1) return null;
  return (
    <div
      style={{
        fontFamily: sans,
        fontSize: size,
        fontWeight: weight,
        lineHeight: 1.08,
        letterSpacing: size > 60 ? "-0.036em" : "-0.014em",
        color: tint,
        opacity: 1 - gone,
        ...style,
      }}
    >
      {text.split(" ").map((word, index) => {
        const share = interpolate(frame, [at + index * step, at + index * step + 34], [0, 1], {
          easing: settle,
          extrapolateLeft: "clamp",
          extrapolateRight: "clamp",
        });
        return (
          <span key={`${word}-${index}`}>
            <span
              style={{
                display: "inline-block",
                opacity: share,
                transform: `translateY(${(1 - share) * size * 0.42}px)`,
              }}
            >
              {word}
            </span>{" "}
          </span>
        );
      })}
    </div>
  );
};
