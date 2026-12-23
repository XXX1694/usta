import type { ReactNode } from "react";
import { DoneHead } from "../logo/Done";
import { VIEW } from "../logo/shape";
import { Scanning, Shining, Typed } from "../logo/Thinking";

type Place = { left: number; top: number; side: number; strength?: number };

const Sheet = ({ left, top, side, strength = 1, children }: Place & { children: ReactNode }) => (
  <svg
    width={side}
    height={side}
    viewBox={VIEW}
    style={{ position: "absolute", left: left - side / 2, top: top - side / 2, overflow: "visible", opacity: strength }}
  >
    {children}
  </svg>
);

type Alive = Place & { seconds: number; id: string };

export const WritingEagle = ({ seconds, id, merge = 0, ...place }: Alive & { merge?: number }) => (
  <Sheet {...place}>
    <Typed seconds={seconds} id={id} merge={merge} />
  </Sheet>
);

export const ThinkingEagle = ({ seconds, id, ...place }: Alive) => (
  <Sheet {...place}>
    <Shining seconds={seconds} id={id} />
  </Sheet>
);

export const ReadingEagle = ({ seconds, id, ...place }: Alive) => (
  <Sheet {...place}>
    <Scanning seconds={seconds} id={id} />
  </Sheet>
);

export const ProudEagle = ({ seconds, id, ...place }: Alive) => (
  <Sheet {...place}>
    <DoneHead age={seconds} id={id} />
  </Sheet>
);
