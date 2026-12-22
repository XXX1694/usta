import { Composition, Still } from "remotion";
import { Cover, COVER_HEIGHT, COVER_WIDTH } from "./Cover";
import { Teaser } from "./Teaser";
import { FPS, HEIGHT, TOTAL, WIDTH } from "./time";

export const Root = () => (
  <>
    <Composition id="Teaser" component={Teaser} durationInFrames={TOTAL} fps={FPS} width={WIDTH} height={HEIGHT} defaultProps={{ music: true }} />
    <Still id="Cover" component={Cover} width={COVER_WIDTH} height={COVER_HEIGHT} defaultProps={{ still: "cover-code", width: 1180, height: 900 }} />
  </>
);
