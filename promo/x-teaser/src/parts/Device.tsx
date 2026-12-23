import { useId } from "react";
import { color } from "../look";
import type { Pane } from "./AppWindow";
import { FINE } from "./Stage";

type Kind = "iphone" | "pixel";
type Edge = "left" | "right";
type Key = { edge: Edge; from: number; to: number };

export type Device = { kind: Kind; x: number; y: number; width: number; height: number };

const SHAPES: Record<Kind, { corner: number; bezel: number; glass: number; keys: Key[]; seams: number[] }> = {
  iphone: {
    corner: 42.5 / 244.5,
    bezel: 10 / 244.5,
    glass: 34.6 / 244.5,
    keys: [
      { edge: "left", from: 0.176, to: 0.214 },
      { edge: "left", from: 0.245, to: 0.314 },
      { edge: "left", from: 0.332, to: 0.401 },
      { edge: "right", from: 0.287, to: 0.4 },
    ],
    seams: [0.118, 0.882],
  },
  pixel: {
    corner: 20 / 170,
    bezel: 7.4 / 170,
    glass: 14.6 / 170,
    keys: [
      { edge: "right", from: 0.27, to: 0.33 },
      { edge: "right", from: 0.365, to: 0.485 },
    ],
    seams: [0.1, 0.9],
  },
};

const RIM = 3.4 / 244.5;
const OUT = 1.9 / 244.5;
const DEEP = 0.118;
const STEP = 1.6;

export const glassOf = ({ kind, x, y, width, height }: Device): Pane => {
  const inset = SHAPES[kind].bezel * width;
  return { x: x + inset, y: y + inset, width: width - inset * 2, height: height - inset * 2, round: SHAPES[kind].glass * width };
};

const outer = (left: number, top: number, width: number, height: number, round: number) =>
  `M${left + round} ${top}H${left + width - round}A${round} ${round} 0 0 1 ${left + width} ${top + round}V${top + height - round}A${round} ${round} 0 0 1 ${left + width - round} ${top + height}H${left + round}A${round} ${round} 0 0 1 ${left} ${top + height - round}V${top + round}A${round} ${round} 0 0 1 ${left + round} ${top}Z`;

const shade = (share: number) => {
  const chamfer = Math.max(0, 1 - Math.min(share, 1 - share) / 0.09);
  const tone = 46 + 26 * Math.sin(Math.PI * share) + 92 * chamfer * (1 - share * 0.55);
  return `rgb(${tone}, ${tone + 1}, ${tone + 5})`;
};

export const Thickness = ({ device, zoom, strength = 1 }: { device: Device; zoom: number; strength?: number }) => {
  const { kind, x, y, width, height } = device;
  const deep = DEEP * width * zoom;
  const count = Math.max(6, Math.round(deep / STEP));
  const grown = OUT * width;
  const glass = glassOf(device);
  const under = 2 * (width / 244.5);
  if (strength <= 0) return null;
  return (
    <>
      {Array.from({ length: count }, (_, index) => {
        const share = 1 - index / (count - 1);
        const tone = shade(share);
        const middle = Math.abs(share - 0.5) < 0.2;
        return (
          <div
            key={index}
            style={{
              position: "absolute",
              left: (x - grown) * FINE,
              top: (y - grown) * FINE,
              width: (width + grown * 2) * FINE,
              height: (height + grown * 2) * FINE,
              borderRadius: (SHAPES[kind].corner * width + grown) * FINE,
              background: tone,
              transform: `translateZ(${-share * deep}px)`,
              opacity: strength,
            }}
          >
            {middle &&
              SHAPES[kind].keys.map(({ edge, from, to }) => (
                <div
                  key={`${edge}-${from}`}
                  style={{
                    position: "absolute",
                    [edge]: -1.7 * (width / 244.5) * FINE,
                    top: from * height * FINE,
                    width: 3 * (width / 244.5) * FINE,
                    height: (to - from) * height * FINE,
                    borderRadius: 1.4 * (width / 244.5) * FINE,
                    background: "#8b8c92",
                  }}
                />
              ))}
          </div>
        );
      })}
      <div
        style={{
          position: "absolute",
          left: (glass.x - under) * FINE,
          top: (glass.y - under) * FINE,
          width: (glass.width + under * 2) * FINE,
          height: (glass.height + under * 2) * FINE,
          borderRadius: (glass.round + under) * FINE,
          background: "#020203",
          transform: "translateZ(0.1px)",
          opacity: strength,
        }}
      />
    </>
  );
};

type FaceProps = { device: Device; strength?: number; held?: number; glare?: number };

export const Face = ({ device, strength = 1, held = 0, glare = 0 }: FaceProps) => {
  const id = useId().replace(/[^a-z0-9]/gi, "");
  if (strength <= 0) return null;
  const { kind, x, y, width, height } = device;
  const { corner, seams } = SHAPES[kind];
  const unit = width / 244.5;
  const pad = 14 * unit;
  const grown = OUT * width;
  const rim = RIM * width;
  const glass = glassOf(device);
  const round = corner * width;
  const at = (value: number, base: number) => value - base + pad;
  const metal = outer(pad - grown, pad - grown, width + grown * 2, height + grown * 2, round + grown);
  const inner = outer(pad - grown + rim, pad - grown + rim, width + (grown - rim) * 2, height + (grown - rim) * 2, round + grown - rim);
  const screen = outer(at(glass.x, x), at(glass.y, y), glass.width, glass.height, glass.round);
  const gap = 5.6 * unit;
  const sweep = -0.4 + glare * 1.5;
  return (
    <svg
      viewBox={`0 0 ${width + pad * 2} ${height + pad * 2}`}
      style={{
        position: "absolute",
        left: (x - pad) * FINE,
        top: (y - pad) * FINE,
        width: (width + pad * 2) * FINE,
        height: (height + pad * 2) * FINE,
        opacity: strength,
        transform: "translateZ(0.4px)",
        overflow: "visible",
      }}
    >
      <defs>
        <linearGradient id={`metal-${id}`} x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="#c9cacf" />
          <stop offset="0.16" stopColor="#77787e" />
          <stop offset="0.34" stopColor="#a5a6ac" />
          <stop offset="0.52" stopColor="#595a60" />
          <stop offset="0.72" stopColor="#8e8f95" />
          <stop offset="0.88" stopColor="#4b4c51" />
          <stop offset="1" stopColor="#a9aab0" />
        </linearGradient>
        <linearGradient id={`edge-${id}`} x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="#ffffff" stopOpacity="0.95" />
          <stop offset="0.3" stopColor="#ffffff" stopOpacity="0.25" />
          <stop offset="0.65" stopColor="#ffffff" stopOpacity="0.12" />
          <stop offset="1" stopColor="#ffffff" stopOpacity="0.6" />
        </linearGradient>
        <linearGradient id={`glare-${id}`} x1={sweep} y1="0" x2={sweep + 0.55} y2="0.35">
          <stop offset="0" stopColor="#ffffff" stopOpacity="0" />
          <stop offset="0.5" stopColor="#ffffff" stopOpacity="0.1" />
          <stop offset="0.52" stopColor="#ffffff" stopOpacity="0.03" />
          <stop offset="1" stopColor="#ffffff" stopOpacity="0" />
        </linearGradient>
      </defs>
      <path d={`${metal}${inner}`} fill={`url(#metal-${id})`} fillRule="evenodd" />
      {seams.map((share) =>
        [pad - grown, pad + width + grown - rim].map((left) => (
          <rect key={`${share}-${left}`} x={left} y={pad + height * share - 1.1 * unit} width={rim} height={2.2 * unit} fill="#3a3b3f" />
        )),
      )}
      <path d={metal} fill="none" stroke={`url(#edge-${id})`} strokeWidth={0.55 * unit} />
      <path d={`${inner}${screen}`} fill="#020203" fillRule="evenodd" />
      <path d={inner} fill="none" stroke="#000000" strokeWidth={0.7 * unit} />
      <path d={screen} fill="none" stroke="#000000" strokeOpacity={0.55} strokeWidth={0.5 * unit} />
      {kind === "pixel" && <circle cx={pad + width / 2} cy={at(glass.y, y) + 17.7 * unit} r={7.9 * unit} fill="#020203" stroke="#1d1e21" strokeWidth={0.6 * unit} />}
      {glare > 0 && <path d={screen} fill={`url(#glare-${id})`} />}
      {held > 0 && (
        <path
          d={outer(pad - gap, pad - gap, width + gap * 2, height + gap * 2, round + gap)}
          fill="none"
          stroke={color.agent}
          strokeWidth={2.3 * unit}
          strokeOpacity={held}
        />
      )}
    </svg>
  );
};
