// What the main window sends the widget window: the widget's state, the settings it shows and
// the live game with its build (computed in the main window, where the history lives).
import type { OverlaySettings } from '../../core/settings/defaults.ts';
import type { LivePlayer, PlayingGame } from '../../core/live/types.ts';
import type { MatchAnswer } from '../../core/recommendation/generatedTypes.ts';

export interface WidgetState {
  gameActive: boolean;
  moveMode: boolean;
  preview: boolean;
  userHidden: boolean;
  opacity: number;
}

export interface WidgetUpdate {
  state: WidgetState;
  language: string;
  overlay: OverlaySettings;
  game: PlayingGame | null;
  opp: LivePlayer | null;
  // Null when the engine has none to give.
  model: MatchAnswer | null;
}

export const WIDGET_UPDATE = 'widget:update';
export const WIDGET_READY = 'widget:ready';
// From the widget's size slider (move mode) to the main window, which owns the settings.
export const WIDGET_SCALE = 'widget:scale';
export const SCALE_MIN = 0.6;
export const SCALE_MAX = 1.4;
