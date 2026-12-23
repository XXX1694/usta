import { WHOLE } from "./AppWindow";
import { FINE } from "./Stage";

const LAYERS = 12;
const STEP = 1.5;

export const Slab = ({ strength }: { strength: number }) =>
  strength <= 0 ? null : (
    <>
      {Array.from({ length: LAYERS }, (_, index) => (
        <div
          key={index}
          style={{
            position: "absolute",
            left: 0,
            top: 0,
            width: WHOLE.width * FINE,
            height: WHOLE.height * FINE,
            borderRadius: WHOLE.round * FINE,
            background: index === 0 ? "#6a6b71" : "#26272a",
            transform: `translateZ(${-(LAYERS - index) * STEP}px)`,
            opacity: strength,
          }}
        />
      ))}
    </>
  );
