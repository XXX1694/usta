import "@fontsource-variable/inter/opsz.css";
import "@fontsource-variable/jetbrains-mono";
import { Easing } from "remotion";

export const color = {
  ground: "#050505",
  text: "#ededed",
  quiet: "#9b9b9b",
  line: "#242424",
  agent: "#2ddcc8",
  person: "#f7b53c",
  wrong: "#ff7a7a",
};

export const sans = "'Inter Variable', sans-serif";

export const settle = Easing.bezier(0.16, 1, 0.3, 1);
export const glide = Easing.bezier(0.7, 0, 0.18, 1);
export const plunge = Easing.bezier(0.7, 0, 0.9, 0.5);

export const HANDLE = "@serikbay_a04";
