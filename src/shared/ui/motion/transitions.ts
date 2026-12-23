// The app's movements, named after what they are for. All are short: the screens are read in the
// middle of a match, so motion explains a change and never makes anyone wait for it.
import type { Transition } from 'motion/react';

// Fast at first and settling softly: what appears.
export const EASE_OUT: [number, number, number, number] = [0.16, 1, 0.3, 1];

// Something going from one place to another (the line under the chosen one, a row changing order): no overshoot.
export const GLIDE: Transition = { type: 'spring', stiffness: 520, damping: 44, mass: 0.9 };

// Something that has just happened (a pick, a kill, enough gold): a small overshoot.
export const POP: Transition = { type: 'spring', stiffness: 460, damping: 22 };

// A bar filling up.
export const FILL: Transition = { type: 'spring', stiffness: 120, damping: 24 };

// What opens over the screen, and how it leaves: faster, since it is no longer of interest.
export const OPEN: Transition = { type: 'spring', stiffness: 480, damping: 36 };
export const LEAVE: Transition = { duration: 0.14, ease: 'easeIn' };

// Figures going from one value to the next, and charts drawing themselves.
export const COUNT: Transition = { duration: 0.6, ease: EASE_OUT };
// The chart at an even pace, so that it is seen going from the start of the match to its end.
export const DRAW: Transition = { duration: 0.75, ease: [0.45, 0, 0.2, 1] };
