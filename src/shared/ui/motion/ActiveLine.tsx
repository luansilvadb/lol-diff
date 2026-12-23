// The horizon line under the chosen one of a few. With a group, it slides from the choice before
// to the new one (one group on screen at a time); without it, it opens from its middle.
import * as m from 'motion/react-m';
import { GLIDE } from './transitions.ts';

export function ActiveLine({ group }: { group?: string }) {
  if (group) return <m.span className="hz" layoutId={`line-${group}`} transition={GLIDE} aria-hidden="true" />;
  return <m.span className="hz" initial={{ scaleX: 0, opacity: 0 }} animate={{ scaleX: 1, opacity: 1 }} transition={GLIDE} aria-hidden="true" />;
}
