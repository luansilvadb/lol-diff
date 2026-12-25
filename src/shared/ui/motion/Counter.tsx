// A figure that rolls to its new value when it changes, so the eye sees which way it went. `from`
// is where it starts the first time; by default it is simply there. It is a `data` element, not a
// span: the sheets style bare spans as captions, and the figure must look like what it is put in.
import { useLayoutEffect } from 'react';
import { animate, useMotionValue, useReducedMotionConfig, useTransform } from 'motion/react';
import * as m from 'motion/react-m';
import { COUNT } from './transitions.ts';

interface Props { value: number; format: (value: number) => string; from?: number }

export function Counter({ value, format, from = value }: Props) {
  const still = useReducedMotionConfig();
  const shown = useMotionValue(still ? value : from);
  const text = useTransform(shown, format);
  // Before the browser paints: a value that arrives from a promise would otherwise be drawn for a
  // frame beside the old figure.
  useLayoutEffect(() => {
    if (still) { shown.set(value); return undefined; }
    const run = animate(shown, value, COUNT);
    return () => run.stop();
  }, [shown, value, still]);
  return <m.data value={value}>{text}</m.data>;
}
