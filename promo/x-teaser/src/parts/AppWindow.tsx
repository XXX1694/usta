import { Video } from "@remotion/media";
import type { ReactNode } from "react";
import { staticFile } from "remotion";
import type { View } from "../camera";
import { color } from "../look";

const WIDE = 1440;
const TALL = 900;
const LIGHTS = ["#ff5f57", "#febc2e", "#28c840"];

type Props = {
  film: string;
  view: View;
  from?: number;
  rate?: number;
  framed?: number;
  children?: ReactNode;
};

export const AppWindow = ({ film, view, from = 0, rate = 1, framed = 0, children }: Props) => (
  <div
    style={{
      position: "absolute",
      left: 0,
      top: 0,
      width: WIDE,
      height: TALL,
      transformOrigin: "0 0",
      transform: `translate(${view.left - view.x * view.zoom}px, ${view.top - view.y * view.zoom}px) scale(${view.zoom})`,
    }}
  >
    <div style={{ position: "absolute", inset: 0, borderRadius: 12, overflow: "hidden" }}>
      <Video
        src={staticFile(`film/${film}.mp4`)}
        trimBefore={from}
        playbackRate={rate}
        muted
        style={{ width: WIDE, height: TALL, display: "block" }}
      />
      {LIGHTS.map((light, index) => (
        <div
          key={light}
          style={{
            position: "absolute",
            left: 19 + index * 20,
            top: 20,
            width: 12,
            height: 12,
            borderRadius: 6,
            background: light,
            opacity: framed,
          }}
        />
      ))}
      {children}
    </div>
    <div
      style={{
        position: "absolute",
        inset: 0,
        borderRadius: 12,
        boxShadow: `inset 0 0 0 1px ${color.line}`,
        opacity: framed,
      }}
    />
  </div>
);

type Pane = { x: number; y: number; width: number; height: number; round?: number };

export const Only = ({ pane, strength = 1 }: { pane: Pane; strength?: number }) => (
  <div
    style={{
      position: "absolute",
      left: pane.x,
      top: pane.y,
      width: pane.width,
      height: pane.height,
      borderRadius: pane.round ?? 0,
      boxShadow: `0 0 0 3000px ${color.ground}`,
      opacity: strength,
    }}
  />
);
