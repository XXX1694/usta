import { Video } from "@remotion/media";
import { useId, type ReactNode } from "react";
import { staticFile } from "remotion";
import type { View } from "../camera";
import { FINE, Stage } from "./Stage";

export type Pane = { x: number; y: number; width: number; height: number; round: number };

export const WHOLE: Pane = { x: 0, y: 0, width: 1440, height: 900, round: 12 };
const LIGHTS = ["#ff5f57", "#febc2e", "#28c840"];

const mix = (from: number, to: number, share: number) => from + (to - from) * share;

export const unfold = (from: Pane, to: Pane, share: number): Pane => ({
  x: mix(from.x, to.x, share),
  y: mix(from.y, to.y, share),
  width: mix(from.width, to.width, share),
  height: mix(from.height, to.height, share),
  round: mix(from.round, to.round, share),
});

type Props = {
  film: string;
  view: View;
  from?: number;
  rate?: number;
  framed?: number;
  clips?: Pane[];
  behind?: ReactNode;
  children?: ReactNode;
};

export const AppWindow = ({ film, view, from = 0, rate = 1, framed = 0, clips = [WHOLE], behind, children }: Props) => {
  const id = `cut-${useId().replace(/[^a-z0-9]/gi, "")}`;
  const edge = clips[0];
  return (
    <Stage view={view}>
      {behind}
      <svg width={0} height={0} style={{ position: "absolute" }}>
        <clipPath id={id} clipPathUnits="objectBoundingBox">
          {clips.map(({ x, y, width, height, round }, index) => (
            <rect
              key={index}
              x={x / WHOLE.width}
              y={y / WHOLE.height}
              width={width / WHOLE.width}
              height={height / WHOLE.height}
              rx={round / WHOLE.width}
              ry={round / WHOLE.height}
            />
          ))}
        </clipPath>
      </svg>
      <div style={{ position: "absolute", left: 0, top: 0, width: WHOLE.width, height: WHOLE.height, zoom: FINE, clipPath: `url(#${id})`, transform: "translateZ(0.2px)" }}>
        <Video src={staticFile(`film/${film}.mp4`)} trimBefore={from} playbackRate={rate} muted style={{ width: WHOLE.width, height: WHOLE.height, display: "block" }} />
        {LIGHTS.map((light, index) => (
          <div key={light} style={{ position: "absolute", left: 19 + index * 20, top: 20, width: 12, height: 12, borderRadius: 6, background: light, opacity: framed }} />
        ))}
      </div>
      <div
        style={{
          position: "absolute",
          left: edge.x * FINE,
          top: edge.y * FINE,
          width: edge.width * FINE,
          height: edge.height * FINE,
          borderRadius: edge.round * FINE,
          boxShadow: `inset 0 0 0 ${1.4 * FINE}px #55565c`,
          opacity: framed,
        }}
      />
      {children}
    </Stage>
  );
};
