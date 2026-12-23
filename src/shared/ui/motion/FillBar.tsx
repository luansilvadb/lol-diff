// The filled part of a bar: it grows from nothing when it appears and then follows its value. With
// reduced motion it is simply there (Motion only stops what moves, not what grows).
import type { CSSProperties } from 'react';
import { useReducedMotionConfig } from 'motion/react';
import * as m from 'motion/react-m';
import { FILL } from './transitions.ts';

// `share` goes from 0 to 1.
export function FillBar({ share, style }: { share: number; style?: CSSProperties }) {
  const still = useReducedMotionConfig();
  return <m.i initial={still ? false : { width: '0%' }} animate={{ width: `${share * 100}%` }} transition={still ? { duration: 0 } : FILL} style={style} />;
}
