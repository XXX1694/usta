import type { ReactNode } from "react";

type Props = { x?: number; y?: number; pitch?: number; yaw?: number; roll?: number; depth?: number; reach?: number; children: ReactNode };

export const Space = ({ x = 960, y = 540, pitch = 0, yaw = 0, roll = 0, depth = 0, reach = 2300, children }: Props) => (
  <div style={{ position: "absolute", inset: 0, perspective: reach, perspectiveOrigin: "50% 50%" }}>
    <div
      style={{
        position: "absolute",
        inset: 0,
        transformStyle: "preserve-3d",
        transformOrigin: `${x}px ${y}px`,
        transform: `translateZ(${depth}px) rotateX(${pitch}deg) rotateY(${yaw}deg) rotateZ(${roll}deg)`,
      }}
    >
      {children}
    </div>
  </div>
);
