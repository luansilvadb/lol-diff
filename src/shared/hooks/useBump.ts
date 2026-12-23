// Makes an element jump in place when a value changes, to catch the eye on what just happened
// (a pick, a kill). Nothing when it first appears, nor when the value goes away (null).
import { useEffect, useRef, type RefObject } from 'react';
import { animate, useReducedMotionConfig } from 'motion/react';
import { POP } from '../ui/motion/transitions.ts';

export function useBump(ref: RefObject<HTMLElement | null>, value: unknown, scale = 1.35) {
  const still = useReducedMotionConfig();
  const last = useRef(value);
  useEffect(() => {
    if (last.current === value) return undefined;
    last.current = value;
    if (!ref.current || still || value === null) return undefined;
    const run = animate(ref.current, { scale: [scale, 1] }, POP);
    return () => run.complete();
  }, [ref, value, scale, still]);
}
