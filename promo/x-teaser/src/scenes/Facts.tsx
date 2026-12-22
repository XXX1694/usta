import { interpolate, Sequence, useCurrentFrame } from "remotion";
import { color, plunge, settle } from "../look";
import { AppWindow, type Pane } from "../parts/AppWindow";
import { Space } from "../parts/Space";
import { Words } from "../parts/Words";
import { beat, WIDTH } from "../time";

const COMPOSER = { x: 300, y: 752, width: 652, height: 140, round: 0 };
const CHECKS = { x: 300, y: 252, width: 652, height: 160, round: 0 };

const hold = { extrapolateLeft: "clamp", extrapolateRight: "clamp" } as const;

type FactProps = { text: string; note?: string; proof?: Pane; bright?: boolean };

const Fact = ({ text, note, proof, bright = false }: FactProps) => {
  const frame = useCurrentFrame();
  const enter = interpolate(frame, [0, 26], [0, 1], { easing: settle, ...hold });
  const ground = bright ? color.agent : color.ground;
  return (
    <div style={{ position: "absolute", inset: 0, background: ground }}>
      <div style={{ position: "absolute", inset: 0, transform: `scale(${1 + frame * 0.0005})` }}>
        {proof && (
          <Space x={960} y={720} pitch={34 - 26 * enter} depth={-260 * (1 - enter)}>
            <AppWindow film="a-pair" from={330} clips={[proof]} view={{ x: proof.x + proof.width / 2, y: proof.y + proof.height / 2, zoom: 2.1, left: WIDTH / 2, top: 740 }} />
          </Space>
        )}
        <div style={{ position: "absolute", left: 0, right: 0, top: proof ? 296 : note ? 410 : 420, textAlign: "center", whiteSpace: "nowrap" }}>
          <Words text={text} at={-5} size={156} weight={680} step={2} tint={bright ? color.ground : color.text} />
        </div>
        {note && (
          <div style={{ position: "absolute", left: 0, right: 0, top: 626, textAlign: "center" }}>
            <Words text={note} at={6} size={58} weight={500} step={2} tint={bright ? "#0b4a43" : color.quiet} />
          </div>
        )}
      </div>
    </div>
  );
};

const FACTS: (FactProps & { from: number; to: number })[] = [
  { from: 0, to: 2, text: "Your own Claude Code.", proof: COMPOSER },
  { from: 2, to: 5, text: "Tests after every turn.", proof: CHECKS },
  { from: 5, to: 7, text: "Native Rust. No Electron.", note: "Drawn on the GPU" },
  { from: 7, to: 10, text: "Open source.", note: "MIT or Apache-2.0", bright: true },
];

const Flood = () => {
  const frame = useCurrentFrame();
  const share = interpolate(frame, [0, 11], [0, 1], { easing: plunge, ...hold });
  return <div style={{ position: "absolute", inset: 0, background: color.agent, clipPath: `circle(${13 + share * 1300}px at 931px 551px)` }} />;
};

export const Facts = () => (
  <>
    {FACTS.map(({ from, to, ...fact }) => (
      <Sequence key={fact.text} from={beat(from)} durationInFrames={beat(to) - beat(from)} premountFor={30}>
        <Fact {...fact} />
      </Sequence>
    ))}
    <Sequence from={beat(7) - 11} durationInFrames={11}>
      <Flood />
    </Sequence>
  </>
);
