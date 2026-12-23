// Draws a chart from left to right when it appears, by uncovering what is inside. Later values
// just take their place. It works on a dashed line and on an area as well as on a plain line. With
// reduced motion it is there at once.
import { useId, useState, type ReactNode } from 'react';
import { useReducedMotionConfig } from 'motion/react';
import * as m from 'motion/react-m';
import { DRAW } from '../motion/transitions.ts';

// Room for the thickness of a line that runs along the edge.
const EDGE = 20;

export function DrawIn({ width, height, children }: { width: number; height: number; children: ReactNode }) {
  const id = useId().replace(/:/g, '');
  const still = useReducedMotionConfig();
  // A window made wider must not uncover the chart bit by bit again.
  const [drawn, setDrawn] = useState(false);
  return (
    <>
      <clipPath id={id}>
        <m.rect x={-EDGE} y={-EDGE} height={height + 2 * EDGE} initial={still ? false : { width: 0 }} animate={{ width: width + 2 * EDGE }}
          transition={still || drawn ? { duration: 0 } : DRAW} onAnimationComplete={() => setDrawn(true)} />
      </clipPath>
      <g clipPath={`url(#${id})`}>{children}</g>
    </>
  );
}
