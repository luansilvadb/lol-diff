// The thin line under the chosen one of a few. It slides from the choice before to the new one (one
// group on screen at a time).
import * as m from 'motion/react-m';
import { GLIDE } from './transitions.ts';

export function ActiveLine({ group }: { group: string }) {
  return <m.span className="hz" layoutId={`line-${group}`} transition={GLIDE} aria-hidden="true" />;
}
