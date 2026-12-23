import { color } from "../look";

type Props = { left: number; top: number; radius: number; tint?: string; strength?: number };

export const COVERS = 2100;

export const Dot = ({ left, top, radius, tint = color.agent, strength = 1 }: Props) =>
  radius <= 0 ? null : (
    <div
      style={{
        position: "absolute",
        left: left - radius,
        top: top - radius,
        width: radius * 2,
        height: radius * 2,
        borderRadius: "50%",
        background: tint,
        opacity: strength,
      }}
    />
  );
