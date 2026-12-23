import type { ReactNode } from "react";
import type { View } from "../camera";

export const FINE = 2;
const WIDTH = 1440;
const HEIGHT = 900;

export const Stage = ({ view, children }: { view: View; children: ReactNode }) => (
  <div
    style={{
      position: "absolute",
      left: 0,
      top: 0,
      width: WIDTH * FINE,
      height: HEIGHT * FINE,
      transformOrigin: "0 0",
      transformStyle: "preserve-3d",
      transform: `translate(${view.left - view.x * view.zoom}px, ${view.top - view.y * view.zoom}px) scale(${view.zoom / FINE})`,
    }}
  >
    {children}
  </div>
);
