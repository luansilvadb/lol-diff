// The line under the chosen section of the sidebar. It does not travel, which would take it over the
// icons and names in between: the old one draws into a dot where it is and, at the same time, the
// new one stretches out of a dot under its own icon.
import { AnimatePresence, useReducedMotionConfig } from 'motion/react';
import * as m from 'motion/react-m';
import { LEAVE, POP } from './transitions.ts';

// The 24x2px line of .nav-btn .hz seen as a 4px dot. Scaled rather than resized, so that nothing is
// laid out again and both halves grow from the centre.
const DOT = { scaleX: 4 / 24, scaleY: 2 };
// Opacity is named for a line chosen again while still leaving, which has to fade back in.
const LINE = { scaleX: 1, scaleY: 1, opacity: 1 };
const GONE = { ...DOT, opacity: 0, transition: LEAVE };

export function MorphLine({ active }: { active: boolean }) {
  // Reduced motion (MotionRoot) stills the scaling but not the fade, which would leave a dot behind
  // for a moment: the line then just changes place.
  if (useReducedMotionConfig()) return active ? <span className="hz" aria-hidden="true" /> : null;
  return (
    <AnimatePresence initial={false}>
      {active ? <m.span key="line" className="hz" aria-hidden="true" initial={DOT} animate={LINE} exit={GONE} transition={POP} /> : null}
    </AnimatePresence>
  );
}
