import type { CSSProperties } from "react";
import { color, sans } from "../look";

type Props = { size: number; rest?: string; dot?: number; height?: number; spark?: number; style?: CSSProperties };

export const Wordmark = ({ size, rest = "sta", dot = 0.2, height = 0.592, spark = 1, style }: Props) => (
  <div style={{ fontFamily: sans, fontSize: size, fontWeight: 650, letterSpacing: "-0.05em", lineHeight: 1, color: color.text, whiteSpace: "nowrap", ...style }}>
    <span style={{ position: "relative", display: "inline-block" }}>
      U
      <span
        style={{
          position: "absolute",
          left: "calc(50% + 0.025em)",
          top: `${height}em`,
          width: `${dot}em`,
          height: `${dot}em`,
          borderRadius: "50%",
          background: color.agent,
          transform: `translate(-50%, -50%) scale(${spark})`,
        }}
      />
    </span>
    {rest}
  </div>
);
