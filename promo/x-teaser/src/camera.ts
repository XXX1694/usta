import { interpolate } from "remotion";

export type View = { x: number; y: number; zoom: number; left: number; top: number };
export type Shot = View & { at: number; ease?: (share: number) => number };

const mix = (from: number, to: number, share: number) => from + (to - from) * share;

export const viewAt = (shots: Shot[], frame: number): View => {
  const next = shots.findIndex((shot) => shot.at > frame);
  if (next === 0) return shots[0];
  if (next === -1) return shots[shots.length - 1];
  const from = shots[next - 1];
  const to = shots[next];
  const share = interpolate(frame, [from.at, to.at], [0, 1], { easing: to.ease });
  const zoom = Math.exp(mix(Math.log(from.zoom), Math.log(to.zoom), share));
  const travel = Math.abs(to.zoom - from.zoom) < 0.001 ? share : (1 / zoom - 1 / from.zoom) / (1 / to.zoom - 1 / from.zoom);
  return {
    x: mix(from.x, to.x, travel),
    y: mix(from.y, to.y, travel),
    zoom,
    left: mix(from.left, to.left, share),
    top: mix(from.top, to.top, share),
  };
};

export const project = (view: View, x: number, y: number) => ({
  left: view.left + (x - view.x) * view.zoom,
  top: view.top + (y - view.y) * view.zoom,
});
