import { useLayoutEffect, useMemo, useRef } from "react";
import { color } from "../look";

const TAU = Math.PI * 2;
const FOLDS = 6;

type Dot = { x: number; y: number; reach: number; ink: number };
type Point = [number, number];

const horn = (side: number): Point[] => {
  const points: Point[] = [];
  for (let step = 0; step <= 26; step += 1) points.push([168 + step * 5.2, 0]);
  const turns = TAU * 1.42;
  for (let step = 0; step <= 150; step += 1) {
    const turn = (step / 150) * turns;
    const radius = 84 * (1 - (step / 150) ** 0.86 * 0.86);
    points.push([303 + radius * Math.sin(turn), side * (84 - radius * Math.cos(turn))]);
  }
  return points;
};

const diamond = (along: number, aside: number, size: number): Point[] => {
  const points: Point[] = [];
  for (let step = 0; step < 24; step += 1) {
    const share = (step % 6) / 6;
    const corner = Math.floor(step / 6);
    const [fromX, fromY] = [[1, 0], [0, 1], [-1, 0], [0, -1]][corner];
    const [toX, toY] = [[0, 1], [-1, 0], [0, -1], [1, 0]][corner];
    points.push([along + size * (fromX + (toX - fromX) * share), aside + size * (fromY + (toY - fromY) * share)]);
  }
  return points;
};

const strokes = (): Point[] => {
  const base = [...horn(1), ...horn(-1), ...diamond(442, 0, 30)];
  return Array.from({ length: FOLDS }, (_, fold) => {
    const angle = (fold * TAU) / FOLDS + TAU / 12;
    return base.map(([u, v]): Point => [u * Math.cos(angle) - v * Math.sin(angle), u * Math.sin(angle) + v * Math.cos(angle)]);
  }).flat();
};

const field = (pitch: number, wide: number, tall: number, scale: number): Dot[] => {
  const line = strokes().map(([x, y]): Point => [x * scale, y * scale]);
  const dots: Dot[] = [];
  const row = (pitch * Math.sqrt(3)) / 2;
  const rows = Math.ceil(tall / 2 / row) + 1;
  const columns = Math.ceil(wide / 2 / pitch) + 1;
  for (let down = -rows; down <= rows; down += 1) {
    for (let across = -columns; across <= columns; across += 1) {
      const x = (across + (Math.abs(down) % 2) / 2) * pitch;
      const y = down * row;
      const near = line.reduce((best, [px, py]) => Math.min(best, (px - x) ** 2 + (py - y) ** 2), Infinity);
      const ink = Math.max(0, Math.min(1, (17 * scale - Math.sqrt(near)) / (13 * scale)));
      dots.push({ x, y, reach: Math.hypot(x, y), ink });
    }
  }
  return dots;
};

type Props = {
  left: number;
  top: number;
  width: number;
  height: number;
  wave: number;
  seconds: number;
  strength?: number;
  ground?: number;
  pitch?: number;
  scale?: number;
  hollow?: number;
  clear?: { left: number; top: number; radius: number };
};

export const Ornament = ({ left, top, width, height, wave, seconds, strength = 1, ground = 1, pitch = 14, scale = 1, hollow = 0, clear }: Props) => {
  const canvas = useRef<HTMLCanvasElement>(null);
  const extent = 2 * Math.max(width, height);
  const dots = useMemo(() => field(pitch, extent, height * 1.6, scale), [pitch, extent, height, scale]);
  useLayoutEffect(() => {
    const pen = canvas.current?.getContext("2d");
    if (!pen) return;
    pen.clearRect(0, 0, width, height);
    for (const dot of dots) {
      const x = left + dot.x;
      const y = top + dot.y;
      if (x < -9 || y < -9 || x > width + 9 || y > height + 9 || dot.reach < hollow) continue;
      if (clear && Math.hypot(x - clear.left, y - clear.top) < clear.radius) continue;
      const passed = Math.max(0, Math.min(1, (wave - dot.reach) / 150));
      if (passed === 0) continue;
      const crest = Math.sin(passed * Math.PI);
      const breath = 0.82 + 0.18 * Math.sin(seconds * 2.4 - dot.reach / 70);
      const inked = dot.ink * strength;
      const radius = (0.075 + inked * 0.36 + crest * 0.14) * pitch * (0.4 + 0.6 * passed);
      pen.beginPath();
      pen.arc(x, y, radius, 0, TAU);
      pen.fillStyle = dot.ink > 0.02 || crest > 0.05 ? color.agent : "#ffffff";
      pen.globalAlpha = Math.min(1, dot.ink > 0.02 ? inked * breath + crest * 0.25 + 0.08 * ground * (1 - inked) : crest * 0.5 + 0.1 * ground * (1 - crest));
      pen.fill();
    }
    pen.globalAlpha = 1;
  });
  return <canvas ref={canvas} width={width} height={height} style={{ position: "absolute", left: 0, top: 0 }} />;
};
