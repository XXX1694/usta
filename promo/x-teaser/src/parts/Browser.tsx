import type { Pane } from "./AppWindow";
import { FINE } from "./Stage";

const BAR = 8;
const EDGE = 1;

export const Browser = ({ page }: { page: Pane }) => (
  <svg
    viewBox={`0 0 ${page.width + 8} ${page.height + BAR + 8}`}
    style={{
      position: "absolute",
      left: (page.x - 4) * FINE,
      top: (page.y - BAR - 4) * FINE,
      width: (page.width + 8) * FINE,
      height: (page.height + BAR + 8) * FINE,
      transform: "translateZ(0.4px)",
    }}
  >
    <path
      fill="#1b1c1f"
      fillRule="evenodd"
      d={`M${4 + 5} 4H${4 + page.width - 5}a5 5 0 0 1 5 5V${4 + BAR + page.height - 5}a5 5 0 0 1 -5 5H${4 + 5}a5 5 0 0 1 -5 -5V9a5 5 0 0 1 5 -5Z M${4 + EDGE} ${4 + BAR}V${4 + BAR + page.height - 5}a4 4 0 0 0 4 4H${4 + page.width - EDGE - 4}a4 4 0 0 0 4 -4V${4 + BAR}Z`}
    />
    <rect x={4} y={4} width={page.width} height={page.height + BAR} rx={5} fill="none" stroke="#5c5d63" strokeWidth={0.8} />
    {[0, 1, 2].map((dot) => (
      <circle key={dot} cx={4 + 6 + dot * 4} cy={4 + BAR / 2} r={1.15} fill="#5c5d63" />
    ))}
    <rect x={4 + 26} y={4 + 2.1} width={page.width - 52} height={BAR - 4.2} rx={1.9} fill="#2b2c30" />
  </svg>
);
