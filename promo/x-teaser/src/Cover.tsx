import { AbsoluteFill, Img, staticFile } from "remotion";
import { color, sans } from "./look";
import { EYE, HEAD, VIEW } from "./logo/shape";
import { Ornament } from "./parts/Ornament";
import { Wordmark } from "./parts/Wordmark";

export const COVER_WIDTH = 1280;
export const COVER_HEIGHT = 640;

type Pane = { still: string; width: number; height: number; left: number; top: number; zoom: number; shiftX?: number; shiftY?: number };

const LIGHTS = ["#ff5f57", "#febc2e", "#28c840"];

const Pane = ({ still, width, height, left, top, zoom, shiftX = 0, shiftY = 0 }: Pane) => (
  <div
    style={{
      position: "absolute",
      left,
      top,
      width: width * zoom,
      height: height * zoom,
      borderRadius: 14,
      overflow: "hidden",
      background: color.ground,
      boxShadow: "0 0 0 1px #343434",
    }}
  >
    <Img src={staticFile(`still/${still}.png`)} style={{ position: "absolute", left: -shiftX * zoom, top: -shiftY * zoom, width: width * zoom }} />
    {LIGHTS.map((light, index) => (
      <div
        key={light}
        style={{ position: "absolute", left: (19 + index * 20) * zoom, top: 20 * zoom, width: 12 * zoom, height: 12 * zoom, borderRadius: "50%", background: light }}
      />
    ))}
  </div>
);

export const Cover = ({ still, width, height }: { still: string; width: number; height: number }) => (
  <AbsoluteFill style={{ background: color.ground, overflow: "hidden", fontFamily: sans, color: color.text }}>
    <Ornament left={930} top={306} width={COVER_WIDTH} height={COVER_HEIGHT} wave={4000} seconds={0.6} strength={0.75} ground={0.7} pitch={11} scale={0.92} />
    <Pane still={still} width={width} height={height} left={604} top={118} zoom={0.63} />
    <svg width={118} height={118} viewBox={VIEW} style={{ position: "absolute", left: 66, top: 112, overflow: "visible" }}>
      <path d={`${HEAD}${EYE}`} fill={color.agent} fillRule="evenodd" />
    </svg>
    <Wordmark size={138} style={{ position: "absolute", left: 204, top: 104 }} />
    <div style={{ position: "absolute", left: 70, top: 288, fontSize: 68, fontWeight: 600, letterSpacing: "-0.038em", lineHeight: 1.06, whiteSpace: "nowrap" }}>
      The first Kazakh
      <br />
      agentic IDE
    </div>
    <div style={{ position: "absolute", left: 72, top: 476, fontSize: 32, fontWeight: 450, letterSpacing: "-0.014em", lineHeight: 1.32, color: color.quiet, whiteSpace: "nowrap" }}>
      Your Claude Code, with live
      <br />
      iPhone and Android inside
    </div>
  </AbsoluteFill>
);
