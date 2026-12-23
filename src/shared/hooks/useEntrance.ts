// Brings the pieces inside an element in, one after the other: when it appears and again each time
// `replay` changes (another tab, another champion). The pieces are plain elements found by a
// selector, so the components that draw them know nothing about it, and they are left without
// any style of ours once they are in place.
import { useLayoutEffect, useRef, type RefObject } from 'react';
import { animate, useReducedMotionConfig } from 'motion/react';
import { atRest, cascadeDelay, onScreen } from '../lib/cascade.ts';
import { EASE_OUT } from '../ui/motion/transitions.ts';

interface Options {
  // Which pieces, inside the element.
  items?: string;
  // Where they come from, as a CSS transform.
  from?: string;
  // Whether they also fade in; bars growing from their axis do not.
  fade?: boolean;
  // Whether it plays when the element appears, or only when `replay` changes.
  first?: boolean;
  duration?: number;
  // Seconds before the first piece when the element appears; a change in place starts at once.
  delay?: number;
}

const rest = (pieces: HTMLElement[]) => pieces.forEach((p) => { p.style.removeProperty('transform'); p.style.removeProperty('opacity'); });

export function useEntrance(ref: RefObject<HTMLElement | null>, replay: unknown = null, options: Options = {}) {
  const still = useReducedMotionConfig();
  const latest = useRef(options);
  latest.current = options;
  const before = useRef<{ replay: unknown } | null>(null);

  // Before the browser paints, so no piece is seen in place and then gone.
  useLayoutEffect(() => {
    const { items = ':scope > *', from = 'translateY(12px)', fade = true, first = true, duration = 0.45, delay = 0 } = latest.current;
    const appeared = before.current === null;
    before.current = { replay };
    if (!ref.current || (appeared && !first)) return undefined;
    const pieces = onScreen(ref.current.querySelectorAll<HTMLElement>(items), (p) => p.getBoundingClientRect(), window.innerHeight);
    const change = { ...(fade ? { opacity: [0, 1] } : {}), ...(still ? {} : { transform: [from, atRest(from)] }) };
    if (!pieces.length || !Object.keys(change).length) return undefined;
    const run = animate(pieces, change, { duration, ease: EASE_OUT, delay: (i: number) => (appeared ? delay : 0) + cascadeDelay(i, pieces.length, appeared ? 'appear' : 'swap') });
    void run.then(() => rest(pieces));
    return () => { run.cancel(); rest(pieces); };
  }, [ref, replay, still]);
}
