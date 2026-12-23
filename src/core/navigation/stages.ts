// The four steps of a match as the "Now" section shows them, and which one is going on.

export const STAGES = ['draft', 'loading', 'live', 'postgame'] as const;
export type Stage = (typeof STAGES)[number];

export const isStage = (name: string): name is Stage => (STAGES as readonly string[]).includes(name);

export interface MatchSignals {
  // Gameflow phase of the client ('None' without one).
  phase: string;
  // false in modes the app does not follow.
  supported: boolean;
  // A champion select session is open.
  draft: boolean;
  // The game is giving data, real or simulated.
  playing: boolean;
  demo: boolean;
}

export const inChampSelect = (s: MatchSignals) => s.supported && (s.draft || s.phase === 'ChampSelect');

// Between champion select and the first data of the game.
export const isLoading = (s: MatchSignals) =>
  s.supported && !s.playing && !s.demo && (s.phase === 'GameStart' || s.phase === 'InProgress');

// null when nothing is going on. A simulated match gives way to whatever the client is doing.
export function happeningStage(s: MatchSignals): Stage | null {
  if (s.playing && !s.demo) return 'live';
  if (isLoading(s)) return 'loading';
  if (inChampSelect(s)) return 'draft';
  return s.playing ? 'live' : null;
}

// Where the "Now" button of the sidebar leads.
export const nowStage = (s: MatchSignals, lastSeen: Stage): Stage => happeningStage(s) ?? lastSeen;

// What the dot on "Now" announces to someone elsewhere; the simulation announces nothing.
export function activity(s: MatchSignals): 'draft' | 'match' | null {
  const stage = happeningStage(s.demo ? { ...s, playing: false } : s);
  if (!stage) return null;
  return stage === 'draft' ? 'draft' : 'match';
}
