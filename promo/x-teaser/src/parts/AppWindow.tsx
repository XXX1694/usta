import { Video } from "@remotion/media";
import type { ReactNode } from "react";
import { staticFile } from "remotion";
import type { View } from "../camera";
import { color } from "../look";

export type Pane = { x: number; y: number; width: number; height: number; round: number };

export const WHOLE: Pane = { x: 0, y: 0, width: 1440, height: 900, round: 12 };
const LIGHTS = ["#ff5f57", "#febc2e", "#28c840"];
const LAYERS = 9;
const THICK = 4.5;

const mix = (from: number, to: number, share: number) => from + (to - from) * share;

export const unfold = (from: Pane, to: Pane, share: number): Pane => ({
  x: mix(from.x, to.x, share),
  y: mix(from.y, to.y, share),
  width: mix(from.width, to.width, share),
  height: mix(from.height, to.height, share),
  round: mix(from.round, to.round, share),
});

const cut = ({ x, y, width, height, round }: Pane) => `inset(${y}px ${WHOLE.width - x - width}px ${WHOLE.height - y - height}px ${x}px round ${round}px)`;

type Props = {
  film: string;
  view: View;
  from?: number;
  rate?: number;
  framed?: number;
  clip?: Pane;
  body?: Pane;
  solid?: number;
  children?: ReactNode;
};

const FINE = 2;

const at = ({ x, y, width, height, round }: Pane, inset = 0) => ({
  position: "absolute" as const,
  left: (x + inset) * FINE,
  top: (y + inset) * FINE,
  width: (width - inset * 2) * FINE,
  height: (height - inset * 2) * FINE,
  borderRadius: round * FINE,
});

export const AppWindow = ({ film, view, from = 0, rate = 1, framed = 0, clip = WHOLE, body, solid = 1, children }: Props) => (
  <div
    style={{
      position: "absolute",
      left: 0,
      top: 0,
      width: WHOLE.width * FINE,
      height: WHOLE.height * FINE,
      transformOrigin: "0 0",
      transformStyle: "preserve-3d",
      transform: `translate(${view.left - view.x * view.zoom}px, ${view.top - view.y * view.zoom}px) scale(${view.zoom / FINE})`,
    }}
  >
    {body &&
      solid > 0 &&
      Array.from({ length: LAYERS }, (_, layer) => (
        <div
          key={layer}
          style={{
            ...at(body, 1.5),
            background: "#0c0c0d",
            boxShadow: `inset 0 0 0 ${FINE}px ${layer === LAYERS - 1 ? "#5a5a60" : "#2a2a2d"}`,
            transform: `translateZ(${-(LAYERS - layer) * THICK}px)`,
            opacity: solid,
          }}
        />
      ))}
    <div style={{ position: "absolute", left: 0, top: 0, width: WHOLE.width, height: WHOLE.height, zoom: FINE, clipPath: cut(clip) }}>
      <Video src={staticFile(`film/${film}.mp4`)} trimBefore={from} playbackRate={rate} muted style={{ width: WHOLE.width, height: WHOLE.height, display: "block" }} />
      {LIGHTS.map((light, index) => (
        <div key={light} style={{ position: "absolute", left: 19 + index * 20, top: 20, width: 12, height: 12, borderRadius: 6, background: light, opacity: framed }} />
      ))}
      {children}
    </div>
    <div style={{ ...at(clip), boxShadow: `inset 0 0 0 ${FINE}px #343436`, opacity: framed }} />
  </div>
);
