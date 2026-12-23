// The ground of the chosen one of a few, which slides from the one before to the new one. It goes
// inside the chosen one, under its label (styles/choices.css).
import * as m from 'motion/react-m';
import { GLIDE } from './transitions.ts';

// The radius is set here, not in the style sheet: Motion keeps it round while the width changes.
export function ActivePill({ group, radius = 8 }: { group: string; radius?: number }) {
  return <m.span className="pill" layoutId={`pill-${group}`} style={{ borderRadius: radius }} transition={GLIDE} aria-hidden="true" />;
}
