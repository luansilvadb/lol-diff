// How see-through the widget's background may be, and what a saved value is read as.
import { DEFAULTS } from './defaults.ts';

export const OPACITY_MIN = 0.7;

// A value saved below the floor (the slider once went down to 40%) is raised to it; one that is not
// a number at all says nothing about what the player wants, so the default applies.
export function savedOpacity(value: unknown): number {
  if (typeof value !== 'number' || !Number.isFinite(value)) return DEFAULTS.overlay.opacity;
  return Math.min(1, Math.max(OPACITY_MIN, value));
}
